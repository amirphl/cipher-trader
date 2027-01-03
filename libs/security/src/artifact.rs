use cipher_core::Digest256;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

#[must_use]
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> Digest256 {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts arbitrary key lengths");
    mac.update(message);
    Digest256::new(mac.finalize().into_bytes().into())
}

#[must_use]
pub fn sign_artifact(domain: &str, key: &[u8], payload: &[u8]) -> Digest256 {
    let mut separated = Vec::with_capacity(4 + domain.len() + payload.len());
    separated.extend_from_slice(&(domain.len() as u32).to_le_bytes());
    separated.extend_from_slice(domain.as_bytes());
    separated.extend_from_slice(payload);
    hmac_sha256(key, &separated)
}

#[must_use]
pub fn verify_artifact(domain: &str, key: &[u8], payload: &[u8], signature: Digest256) -> bool {
    let expected = sign_artifact(domain, key, payload);
    bool::from(expected.bytes().ct_eq(signature.bytes()))
}
