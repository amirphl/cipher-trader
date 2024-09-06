#![forbid(unsafe_code)]

mod artifact;
mod secret;

pub use artifact::{hmac_sha256, sign_artifact, verify_artifact};
pub use secret::SecretString;
