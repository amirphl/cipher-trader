use cipher_core::{
    CancellationSource, Error, ErrorCode, ErrorDomain, MAX_ERROR_TEXT, OrderId, SessionId,
};

#[test]
fn strong_id_parses_only_canonical_lowercase_text() {
    let parsed = OrderId::parse("00112233-4455-6677-8899-aabbccddeeff").unwrap();
    assert_eq!(parsed.to_string(), "00112233-4455-6677-8899-aabbccddeeff");
    assert!(!parsed.is_nil());
    for invalid in [
        "00112233445566778899aabbccddeeff",
        "00112233-4455-6677-8899-AABBCCDDEEFF",
        "g0112233-4455-6677-8899-aabbccddeeff",
    ] {
        assert!(OrderId::parse(invalid).is_err(), "accepted {invalid}");
    }
}

#[test]
fn strong_id_preserves_domain_and_detects_nil() {
    let session = SessionId::parse("00000000-0000-0000-0000-000000000000").unwrap();
    assert!(session.is_nil());
}

#[test]
fn error_owns_and_bounds_safe_text_at_utf8_boundaries() {
    let long = "x".repeat(300);
    let error = Error::new(
        ErrorCode::ParseFailed,
        ErrorDomain::Core,
        &long,
        false,
        &long,
    );
    assert_eq!(error.message().len(), MAX_ERROR_TEXT);
    assert_eq!(error.context().len(), MAX_ERROR_TEXT);

    let unicode = "a".repeat(127) + "🦀";
    let error = Error::new(
        ErrorCode::ParseFailed,
        ErrorDomain::Core,
        &unicode,
        false,
        "",
    );
    assert_eq!(error.message().len(), 127);
    assert!(error.message().is_char_boundary(error.message().len()));
}

#[test]
fn cancellation_propagates_explicit_source_state() {
    let source = CancellationSource::new();
    assert!(!source.token().cancelled());
    source.cancel();
    assert!(source.token().cancelled());
}
