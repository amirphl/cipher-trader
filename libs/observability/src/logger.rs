use std::fmt;
use std::fmt::Write as _;

const MAX_EVENT_SIZE: usize = 128;
const MAX_KEY_SIZE: usize = 64;
const MAX_VALUE_SIZE: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Debug,
    Info,
    Warning,
    Error,
    Critical,
}

impl Level {
    const fn name(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Critical => "critical",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Secret<'a> {
    pub value: &'a str,
}

impl fmt::Debug for Secret<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("<redacted>")
    }
}

#[derive(Clone, Copy, Debug)]
pub enum FieldValue<'a> {
    Text(&'a str),
    Integer(i64),
    Boolean(bool),
    Secret(Secret<'a>),
}

#[derive(Clone, Copy, Debug)]
pub struct Field<'a> {
    pub key: &'a str,
    pub value: FieldValue<'a>,
}

type Sink<'a> = dyn Fn(&str) + 'a;

pub struct Logger<'a> {
    sink: Option<Box<Sink<'a>>>,
}

impl<'a> Logger<'a> {
    #[must_use]
    pub const fn new() -> Self {
        Self { sink: None }
    }

    #[must_use]
    pub fn with_sink<F>(sink: F) -> Self
    where
        F: Fn(&str) + 'a,
    {
        Self {
            sink: Some(Box::new(sink)),
        }
    }

    pub fn log(&self, level: Level, event: &str, fields: &[Field<'_>]) {
        let mut output = String::with_capacity(256 + fields.len() * 64);
        output.push_str("{\"level\":\"");
        append_text(&mut output, level.name(), 16);
        output.push_str("\",\"event\":\"");
        append_text(&mut output, event, MAX_EVENT_SIZE);
        output.push_str("\",\"fields\":{");
        for (index, field) in fields.iter().enumerate() {
            if index != 0 {
                output.push(',');
            }
            append_field(&mut output, field);
        }
        output.push_str("}}");
        if let Some(sink) = &self.sink {
            sink(&output);
        } else {
            eprintln!("{output}");
        }
    }
}

impl Default for Logger<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn append_text(output: &mut String, value: &str, limit: usize) {
    let truncated = value.len() > limit;
    let mut end = value.len().min(limit);
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    for character in value[..end].chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            value if value <= '\u{1f}' => {
                write!(output, "\\u{:04x}", value as u32).expect("writing to String cannot fail");
            }
            value => output.push(value),
        }
    }
    if truncated {
        output.push_str("...[truncated]");
    }
}

fn append_field(output: &mut String, field: &Field<'_>) {
    output.push('"');
    append_text(output, field.key, MAX_KEY_SIZE);
    output.push_str("\":");
    match field.value {
        FieldValue::Secret(secret) => {
            let _ = secret.value;
            output.push_str("\"<redacted>\"");
        }
        FieldValue::Text(value) => {
            output.push('"');
            append_text(output, value, MAX_VALUE_SIZE);
            output.push('"');
        }
        FieldValue::Boolean(value) => output.push_str(if value { "true" } else { "false" }),
        FieldValue::Integer(value) => {
            write!(output, "{value}").expect("writing to String cannot fail")
        }
    }
}
