#![no_main]

use cipher_numeric::{Decimal, RoundingMode};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data)
        && let Ok(parsed) = Decimal::parse(text)
    {
        let _ = parsed.rescale(6, RoundingMode::HalfEven);
    }
});
