use cipher_security::{SecretString, hmac_sha256, sign_artifact, verify_artifact};

#[test]
fn secret_redacts_formatting_and_requires_explicit_exposure() {
    let secret = SecretString::new("super-secret");
    assert_eq!(format!("{secret}"), "[REDACTED]");
    assert_eq!(format!("{secret:?}"), "[REDACTED]");
    assert_eq!(SecretString::redacted_display(), "[REDACTED]");
    assert_eq!(secret.expose_secret(), "super-secret");
}

#[test]
fn artifact_matches_rfc4231_and_rejects_tampering_or_wrong_domain() {
    let key = [0x0b_u8; 20];
    let signature = hmac_sha256(&key, b"Hi There");
    assert_eq!(
        signature.to_hex(),
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
    );
    let artifact = sign_artifact("cipher-event/v1", &key, b"Hi There");
    assert!(verify_artifact(
        "cipher-event/v1",
        &key,
        b"Hi There",
        artifact
    ));
    assert!(!verify_artifact(
        "cipher-event/v2",
        &key,
        b"Hi There",
        artifact
    ));
    assert!(!verify_artifact(
        "cipher-event/v1",
        &key,
        b"Hi There!",
        artifact
    ));
    assert!(!verify_artifact(
        "cipher-event/v1",
        &[0x0c; 20],
        b"Hi There",
        artifact
    ));
}
