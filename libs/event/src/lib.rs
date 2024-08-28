#![forbid(unsafe_code)]

mod envelope;
mod registry;

pub use envelope::{EventEnvelope, EventKind, Heartbeat, Watermark};
pub use registry::{SchemaDescriptor, SchemaField, SchemaRegistry};
