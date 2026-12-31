use cipher_observability::{Field, FieldValue, Level, Logger, Secret};
use std::sync::{Arc, Mutex};

fn logger() -> (Logger<'static>, Arc<Mutex<String>>) {
    let output = Arc::new(Mutex::new(String::new()));
    let captured = Arc::clone(&output);
    let logger = Logger::with_sink(move |record| *captured.lock().unwrap() = record.to_owned());
    (logger, output)
}

#[test]
fn logger_emits_structured_fields_and_redacts_secrets() {
    let (logger, output) = logger();
    logger.log(
        Level::Info,
        "order_filled",
        &[
            Field {
                key: "order_id",
                value: FieldValue::Text("abc-123"),
            },
            Field {
                key: "credential",
                value: FieldValue::Secret(Secret {
                    value: "raw-secret",
                }),
            },
            Field {
                key: "count",
                value: FieldValue::Integer(2),
            },
            Field {
                key: "success",
                value: FieldValue::Boolean(true),
            },
        ],
    );
    let output = output.lock().unwrap();
    assert!(output.contains("\"event\":\"order_filled\""));
    assert!(output.contains("\"level\":\"info\""));
    assert!(output.contains("\"order_id\":\"abc-123\""));
    assert!(output.contains("\"credential\":\"<redacted>\""));
    assert!(output.contains("\"count\":2"));
    assert!(output.contains("\"success\":true"));
    assert!(!output.contains("raw-secret"));
}

#[test]
fn secret_debug_output_is_redacted() {
    let secret = Secret {
        value: "raw-secret",
    };
    assert_eq!(format!("{secret:?}"), "<redacted>");
    assert!(!format!("{secret:?}").contains("raw-secret"));
}

#[test]
fn logger_escapes_json_and_bounds_text_values() {
    let (logger, output) = logger();
    let oversized = "x".repeat(1100);
    logger.log(
        Level::Warning,
        "input_event",
        &[
            Field {
                key: "quoted",
                value: FieldValue::Text("a\"b\nc"),
            },
            Field {
                key: "large",
                value: FieldValue::Text(&oversized),
            },
        ],
    );
    let output = output.lock().unwrap();
    assert!(output.contains("a\\\"b\\nc"));
    assert!(output.contains("...[truncated]"));
    assert!(output.len() < 1400);
}

#[test]
fn truncation_preserves_utf8_boundaries() {
    let (logger, output) = logger();
    let oversized = "β".repeat(600);
    logger.log(
        Level::Info,
        "unicode_event",
        &[Field {
            key: "unicode",
            value: FieldValue::Text(&oversized),
        }],
    );
    let output = output.lock().unwrap();
    assert!(output.contains("...[truncated]"));
    assert!(std::str::from_utf8(output.as_bytes()).is_ok());
}
