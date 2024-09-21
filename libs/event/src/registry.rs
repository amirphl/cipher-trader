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

impl SchemaDescriptor {
    fn validate(&self) -> Result<()> {
        if self.id.is_empty()
            || self.version == 0
            || self.owner.is_empty()
            || self.canonical_encoding.is_empty()
            || self.max_depth == 0
            || self.max_size == 0
        {
            return Err(event_error(
                ErrorCode::IncompatibleSchema,
                "invalid schema metadata",
            ));
        }
        let mut numbers = std::collections::HashSet::new();
        let mut names = std::collections::HashSet::new();
        for field in &self.fields {
            if field.number == 0
                || field.name.is_empty()
                || !numbers.insert(field.number)
                || !names.insert(&field.name)
            {
                return Err(event_error(
                    ErrorCode::IncompatibleSchema,
                    "invalid or duplicate field identity",
                ));
            }
        }
        Ok(())
    }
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
        descriptor.validate()?;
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
        let versions = self
            .entries
            .iter()
            .flatten()
            .filter(|entry| entry.id == descriptor.id);
        if let Some(previous) = versions
            .clone()
            .filter(|entry| entry.version < descriptor.version)
            .max_by_key(|entry| entry.version)
        {
            Self::check_compatibility(previous, &descriptor)?;
        }
        if let Some(next) = versions
            .filter(|entry| entry.version > descriptor.version)
            .min_by_key(|entry| entry.version)
        {
            Self::check_compatibility(&descriptor, next)?;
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
        base.validate()?;
        candidate.validate()?;
        if base.id != candidate.id
            || candidate.version <= base.version
            || base.unknown_fields != candidate.unknown_fields
            || candidate.max_size < base.max_size
            || candidate.max_depth < base.max_depth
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
            if matching != Some(required) {
                return Err(event_error(
                    ErrorCode::IncompatibleSchema,
                    "required schema field identity or behavior changed",
                ));
            }
        }
        if candidate.fields.iter().any(|field| {
            field.required && !base.fields.iter().any(|old| old.number == field.number)
        }) {
            return Err(event_error(
                ErrorCode::IncompatibleSchema,
                "added schema fields must be optional",
            ));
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
