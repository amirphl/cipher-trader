use cipher_core::{ErrorCode, ErrorDomain, Result, make_error};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaField {
    pub number: u16,
    pub name: String,
    pub required: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaDescriptor {
    pub id: String,
    pub version: u32,
    pub owner: String,
    pub canonical_encoding: String,
    pub max_size: usize,
    pub max_depth: usize,
    pub unknown_fields: bool,
    pub fields: Vec<SchemaField>,
}

pub struct SchemaRegistry<const N: usize> {
    entries: [Option<SchemaDescriptor>; N],
}

impl<const N: usize> SchemaRegistry<N> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: std::array::from_fn(|_| None),
        }
    }

    pub fn register_schema(&mut self, descriptor: SchemaDescriptor) -> Result<()> {
        if self
            .entries
            .iter()
            .flatten()
            .any(|existing| existing.id == descriptor.id && existing.version == descriptor.version)
        {
            return Err(event_error(
                ErrorCode::DuplicateId,
                "schema ID/version is already registered",
            ));
        }
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.is_none()) {
            *entry = Some(descriptor);
            return Ok(());
        }
        Err(event_error(
            ErrorCode::CapacityExceeded,
            "schema registry capacity is exhausted",
        ))
    }

    #[must_use]
    pub fn lookup(&self, id: &str, version: u32) -> Option<&SchemaDescriptor> {
        self.entries
            .iter()
            .flatten()
            .find(|entry| entry.id == id && entry.version == version)
    }

    pub fn check_compatibility(
        base: &SchemaDescriptor,
        candidate: &SchemaDescriptor,
    ) -> Result<()> {
        if base.id != candidate.id
            || candidate.version <= base.version
            || base.owner != candidate.owner
            || base.canonical_encoding != candidate.canonical_encoding
        {
            return Err(event_error(
                ErrorCode::IncompatibleSchema,
                "schema identity, version, owner, or encoding is incompatible",
            ));
        }
        for required in &base.fields {
            let matching = candidate
                .fields
                .iter()
                .find(|field| field.number == required.number);
            if matching.is_none_or(|field| field.required != required.required) {
                return Err(event_error(
                    ErrorCode::IncompatibleSchema,
                    "required schema field identity or behavior changed",
                ));
            }
        }
        Ok(())
    }
}

impl<const N: usize> Default for SchemaRegistry<N> {
    fn default() -> Self {
        Self::new()
    }
}

fn event_error(code: ErrorCode, message: &str) -> cipher_core::Error {
    make_error(code, ErrorDomain::Event, message, false, "")
}
