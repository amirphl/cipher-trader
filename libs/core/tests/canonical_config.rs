use cipher_core::{
    CanonicalReader, CanonicalWriter, ConfigField, ConfigSet, ConfigSource, ConfigValue, ErrorCode,
    MAX_CANONICAL_PAYLOAD, sha256,
};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn canonical_encoding_is_little_endian_and_rejects_bad_input() {
    let mut writer = CanonicalWriter::new();
    writer.u64(0x0102_0304_0506_0708);
    writer.text("ab").unwrap();
    writer.boolean(true);
    assert_eq!(hex(writer.bytes()), "080706050403020102000000616201");

    let mut reader = CanonicalReader::new(writer.bytes());
    assert_eq!(reader.u64().unwrap(), 0x0102_0304_0506_0708);
    assert_eq!(reader.text(4).unwrap(), "ab");
    assert!(reader.boolean().unwrap());
    assert!(reader.finish());
    assert!(CanonicalReader::new(&writer.bytes()[..3]).u64().is_err());
    assert_eq!(
        CanonicalReader::new(&[2]).boolean().unwrap_err().code(),
        ErrorCode::ParseFailed
    );

    let mut invalid_length = CanonicalReader::new(&[5, 0, 0, 0, 1, 2]);
    assert!(invalid_length.bytes(4).is_err());
    assert_eq!(MAX_CANONICAL_PAYLOAD, 16 * 1024 * 1024);
}

#[test]
fn canonical_writer_rejects_oversized_bytes_without_partial_output() {
    let oversized = vec![0_u8; MAX_CANONICAL_PAYLOAD + 1];
    let mut writer = CanonicalWriter::new();
    assert_eq!(
        writer.write_bytes(&oversized).unwrap_err().code(),
        ErrorCode::CapacityExceeded
    );
    assert!(writer.bytes().is_empty());
}

#[test]
fn config_rejects_unencodable_oversized_fields() {
    let oversized = "x".repeat(MAX_CANONICAL_PAYLOAD + 1);
    let field = ConfigField {
        key: oversized,
        value: ConfigValue::Boolean(true),
        source: ConfigSource::Default,
        sensitive: false,
    };
    assert_eq!(
        ConfigSet::create(vec![field]).unwrap_err().code(),
        ErrorCode::CapacityExceeded
    );
}

#[test]
fn sha256_matches_the_standard_abc_vector() {
    assert_eq!(
        sha256(b"abc").to_hex(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

fn fields(reverse: bool) -> Vec<ConfigField> {
    let mut fields = vec![
        ConfigField {
            key: "mode".into(),
            value: ConfigValue::Text("deterministic".into()),
            source: ConfigSource::Cli,
            sensitive: false,
        },
        ConfigField {
            key: "api_key".into(),
            value: ConfigValue::Text("super-secret".into()),
            source: ConfigSource::SecretReference,
            sensitive: true,
        },
    ];
    if reverse {
        fields.reverse();
    }
    fields
}

#[test]
fn config_is_sorted_canonical_and_redacted() {
    let first = ConfigSet::create(fields(false)).unwrap();
    let second = ConfigSet::create(fields(true)).unwrap();
    assert_eq!(first.canonical_bytes(), second.canonical_bytes());
    assert_eq!(first.digest(), second.digest());
    assert!(!first.redacted_display().contains("super-secret"));
    assert!(first.redacted_display().contains("[REDACTED]"));

    let duplicate = ConfigSet::create(vec![
        ConfigField {
            key: "same".into(),
            value: ConfigValue::Integer(1),
            source: ConfigSource::Default,
            sensitive: false,
        },
        ConfigField {
            key: "same".into(),
            value: ConfigValue::Integer(2),
            source: ConfigSource::Cli,
            sensitive: false,
        },
    ]);
    assert_eq!(duplicate.unwrap_err().code(), ErrorCode::DuplicateId);
}
