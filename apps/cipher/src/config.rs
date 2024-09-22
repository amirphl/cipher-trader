use cipher_core::{ConfigField, ConfigSet, ConfigSource, ConfigValue};
use serde::Deserialize;
use std::{fs::File, io::Read, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StartupConfig {
    schema_version: u32,
    log_level: Option<String>,
}

pub fn validate(path: &Path) -> Result<String, &'static str> {
    const MAX_SIZE: u64 = 65_536;
    let mut text = String::new();
    File::open(path)
        .map_err(|_| "cannot open configuration file")?
        .take(MAX_SIZE + 1)
        .read_to_string(&mut text)
        .map_err(|_| "cannot read configuration as UTF-8")?;
    if text.len() as u64 > MAX_SIZE {
        return Err("configuration exceeds 65536 bytes");
    }
    let config: StartupConfig = toml::from_str(&text)
        .map_err(|_| "invalid startup TOML (expected schema_version and optional log_level)")?;
    if config.schema_version != 1 {
        return Err("unsupported startup configuration version");
    }
    let source = if config.log_level.is_some() {
        ConfigSource::File
    } else {
        ConfigSource::Default
    };
    let level = config.log_level.unwrap_or_else(|| "info".into());
    if !matches!(
        level.as_str(),
        "debug" | "info" | "warning" | "error" | "critical"
    ) {
        return Err("unsupported log level");
    }
    let fields = vec![
        ConfigField {
            key: "schema_version".into(),
            value: ConfigValue::Integer(1),
            source: ConfigSource::File,
            sensitive: false,
        },
        ConfigField {
            key: "log_level".into(),
            value: ConfigValue::Text(level),
            source,
            sensitive: false,
        },
    ];
    Ok(ConfigSet::create(fields)
        .map_err(|_| "invalid startup configuration")?
        .digest()
        .to_hex())
}
