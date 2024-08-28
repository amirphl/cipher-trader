use cipher_core::{
    CanonicalWriter, CorrelationId, ErrorCode, ErrorDomain, Result, SessionId, make_error,
};
use cipher_time::{
    ExchangeEventTime, GatewayReceiveTime, LocalReceiveMonotonic, NormalizedTime, TimeQuality,
    TimeUnit, Timestamp,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EventKind {
    Fact = 1,
    Command = 2,
    Effect = 3,
    Observation = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Watermark {
    pub normalized_time_ns: i64,
    pub sequence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heartbeat {
    pub monotonic_elapsed_ns: i64,
    pub event_time_progress_ns: i64,
}

#[derive(Clone, Debug)]
pub struct EventEnvelope {
    pub schema_id: String,
    pub schema_version: u32,
    pub kind: EventKind,
    pub session_id: SessionId,
    pub correlation_id: CorrelationId,
    pub causation_id: Option<CorrelationId>,
    pub ingestion_sequence: u64,
    pub exchange_event_time: Option<ExchangeEventTime>,
    pub gateway_receive_time: Option<GatewayReceiveTime>,
    pub normalized_time: Option<NormalizedTime>,
    pub local_receive_monotonic: Option<LocalReceiveMonotonic>,
    pub watermark: Option<Watermark>,
    pub heartbeat: Option<Heartbeat>,
    pub provenance: Vec<u8>,
}

impl EventEnvelope {
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        if self.provenance.len() > 4096 {
            return Err(make_error(
                ErrorCode::CapacityExceeded,
                ErrorDomain::Event,
                "event provenance exceeds 4096 bytes",
                false,
                "",
            ));
        }
        let mut writer = CanonicalWriter::new();
        writer.text(&self.schema_id)?;
        writer.u32(self.schema_version);
        writer.u8(self.kind as u8);
        writer.write_bytes(self.session_id.bytes())?;
        writer.write_bytes(self.correlation_id.bytes())?;
        writer.boolean(self.causation_id.is_some());
        if let Some(id) = self.causation_id {
            writer.write_bytes(id.bytes())?;
        }
        writer.u64(self.ingestion_sequence);
        write_timestamp(&mut writer, self.exchange_event_time);
        write_timestamp(&mut writer, self.gateway_receive_time);
        write_timestamp(&mut writer, self.normalized_time);
        write_timestamp(&mut writer, self.local_receive_monotonic);
        writer.boolean(self.watermark.is_some());
        if let Some(watermark) = self.watermark {
            writer.i64(watermark.normalized_time_ns);
            writer.u64(watermark.sequence);
        }
        writer.boolean(self.heartbeat.is_some());
        if let Some(heartbeat) = self.heartbeat {
            writer.i64(heartbeat.monotonic_elapsed_ns);
            writer.i64(heartbeat.event_time_progress_ns);
        }
        writer.write_bytes(&self.provenance)?;
        Ok(writer.into_bytes())
    }
}

fn write_timestamp<Domain>(writer: &mut CanonicalWriter, timestamp: Option<Timestamp<Domain>>) {
    writer.boolean(timestamp.is_some());
    if let Some(timestamp) = timestamp {
        writer.i64(timestamp.ticks);
        writer.u8(unit_code(timestamp.unit));
        writer.u8(quality_code(timestamp.quality));
    }
}

const fn unit_code(unit: TimeUnit) -> u8 {
    match unit {
        TimeUnit::Seconds => 9,
        TimeUnit::Milliseconds => 6,
        TimeUnit::Microseconds => 3,
        TimeUnit::Nanoseconds => 0,
    }
}

const fn quality_code(quality: TimeQuality) -> u8 {
    match quality {
        TimeQuality::Exact => 0,
        TimeQuality::SourceDeclared => 1,
        TimeQuality::Converted => 2,
        TimeQuality::Estimated => 3,
        TimeQuality::Synthesized => 4,
        TimeQuality::Missing => 5,
    }
}
