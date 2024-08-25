use crate::{
    CanonicalWriter, Digest256, ErrorCode, ErrorDomain, MAX_CANONICAL_PAYLOAD, Result, make_error,
    sha256,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigValue {
    Boolean(bool),
    Integer(i64),
    Text(String),
    Bytes(Vec<u8>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ConfigSource {
    Default = 0,
    File = 1,
    Environment = 2,
    Cli = 3,
    SecretReference = 4,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigField {
    pub key: String,
    pub value: ConfigValue,
    pub source: ConfigSource,
    pub sensitive: bool,
}

#[derive(Clone, Debug)]
pub struct ConfigSet {
    fields: Vec<ConfigField>,
}

impl ConfigSet {
    pub fn create(mut fields: Vec<ConfigField>) -> Result<Self> {
        for field in &fields {
            let value_too_large = if field.sensitive {
                false
            } else {
                match &field.value {
                    ConfigValue::Text(value) => value.len() > MAX_CANONICAL_PAYLOAD,
                    ConfigValue::Bytes(value) => value.len() > MAX_CANONICAL_PAYLOAD,
                    ConfigValue::Boolean(_) | ConfigValue::Integer(_) => false,
                }
            };
            if field.key.len() > MAX_CANONICAL_PAYLOAD || value_too_large {
                return Err(make_error(
                    ErrorCode::CapacityExceeded,
                    ErrorDomain::Config,
                    "configuration field exceeds canonical payload capacity",
                    false,
                    "",
                ));
            }
        }
        fields.sort_by(|left, right| left.key.cmp(&right.key));
        if fields.windows(2).any(|pair| pair[0].key == pair[1].key) {
            return Err(make_error(
                ErrorCode::DuplicateId,
                ErrorDomain::Config,
                "configuration key is duplicated",
                false,
                "",
            ));
        }
        Ok(Self { fields })
    }

    #[must_use]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut writer = CanonicalWriter::new();
        writer.u32(self.fields.len() as u32);
        for field in &self.fields {
            writer
                .text(&field.key)
                .expect("configuration keys are validated");
            writer.u8(field.source as u8);
            writer.boolean(field.sensitive);
            if field.sensitive {
                writer.u8(0xff);
                writer
                    .text("[REDACTED]")
                    .expect("fixed redaction text is valid");
                continue;
            }
            match &field.value {
                ConfigValue::Boolean(value) => {
                    writer.u8(0);
                    writer.boolean(*value);
                }
                ConfigValue::Integer(value) => {
                    writer.u8(1);
                    writer.i64(*value);
                }
                ConfigValue::Text(value) => {
                    writer.u8(2);
                    writer.text(value).expect("configuration text is validated");
                }
                ConfigValue::Bytes(value) => {
                    writer.u8(3);
                    writer
                        .write_bytes(value)
                        .expect("configuration bytes are validated");
                }
            }
        }
        writer.into_bytes()
    }

    #[must_use]
    pub fn digest(&self) -> Digest256 {
        sha256(&self.canonical_bytes())
    }

    #[must_use]
    pub fn redacted_display(&self) -> String {
        self.fields
            .iter()
            .map(|field| {
                let value = if field.sensitive {
                    "[REDACTED]".to_owned()
                } else {
                    match &field.value {
                        ConfigValue::Boolean(value) => value.to_string(),
                        ConfigValue::Integer(value) => value.to_string(),
                        ConfigValue::Text(value) => value.clone(),
                        ConfigValue::Bytes(value) => format!("<{} bytes>", value.len()),
                    }
                };
                format!("{}={value}", field.key)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[must_use]
    pub fn fields(&self) -> &[ConfigField] {
        &self.fields
    }
}
