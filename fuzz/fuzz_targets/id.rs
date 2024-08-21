#![no_main]

use cipher_core::OrderId;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = OrderId::parse(text);
    }
});
