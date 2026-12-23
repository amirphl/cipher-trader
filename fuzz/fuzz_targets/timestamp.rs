#![no_main]

use cipher_core::CanonicalReader;
use cipher_time::{TimeUnit, rescale};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut reader = CanonicalReader::new(data);
    if let Ok(ticks) = reader.i64() {
        let _ = rescale(ticks, TimeUnit::Nanoseconds, TimeUnit::Seconds);
    }
});
