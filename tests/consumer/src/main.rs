use cipher_observability::Level;
use std::sync::{Arc, Mutex};

fn main() {
    let build = cipher_core::build_info();
    if build.product != "Cipher Trader" || build.rust_edition != 2024 {
        std::process::exit(1);
    }
    let output = Arc::new(Mutex::new(String::new()));
    let captured = Arc::clone(&output);
    let logger = cipher_observability::Logger::with_sink(move |record| {
        *captured.lock().unwrap() = record.to_owned();
    });
    logger.log(Level::Info, "consumer_started", &[]);
    if !output.lock().unwrap().contains("consumer_started") {
        std::process::exit(1);
    }
}
