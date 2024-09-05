use cipher_core::{ErrorCode, ErrorDomain, Result, make_error};
use std::f64::consts::PI;

pub struct TransformVersion;

impl TransformVersion {
    pub const UNIFORM_53: &'static str = "uniform53/v1";
    pub const STANDARD_NORMAL: &'static str = "box-muller-cos/v1";
}

pub fn uniform_uint64(range: u64, draw: u64) -> Result<u64> {
    if range == 0 {
        return Err(rng_error("uniform integer range must be positive"));
    }
    let threshold = range.wrapping_neg() % range;
    if draw < threshold {
        return Err(rng_error("random draw falls in rejection region"));
    }
    Ok(draw % range)
}

#[must_use]
pub const fn uniform_53(draw: u64) -> (f64, u64) {
    let mantissa = draw >> 11;
    (mantissa as f64 / 9_007_199_254_740_992.0, draw)
}

#[must_use]
pub fn standard_normal(words: [u32; 4]) -> [f64; 2] {
    let first = u64::from(words[0]) | (u64::from(words[1]) << 32);
    let second = u64::from(words[2]) | (u64::from(words[3]) << 32);
    let u1 = ((first >> 11) as f64 + 0.5) / 9_007_199_254_740_992.0;
    let u2 = uniform_53(second).0;
    let radius = (-2.0 * u1.ln()).sqrt();
    let angle = 2.0 * PI * u2;
    [radius * angle.cos(), radius * angle.sin()]
}

fn rng_error(message: &str) -> cipher_core::Error {
    make_error(ErrorCode::OutOfRange, ErrorDomain::Rng, message, false, "")
}
