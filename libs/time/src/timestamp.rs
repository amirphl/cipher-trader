use cipher_core::{ErrorCode, ErrorDomain, Result, make_error};
use std::marker::PhantomData;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeUnit {
    Seconds,
    Milliseconds,
    Microseconds,
    Nanoseconds,
}

impl TimeUnit {
    const fn factor(self) -> i64 {
        match self {
            Self::Seconds => 1_000_000_000,
            Self::Milliseconds => 1_000_000,
            Self::Microseconds => 1_000,
            Self::Nanoseconds => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeQuality {
    Exact,
    SourceDeclared,
    Converted,
    Estimated,
    Synthesized,
    Missing,
}

#[derive(Debug)]
pub enum ExchangeEventDomain {}
#[derive(Debug)]
pub enum GatewayReceiveDomain {}
#[derive(Debug)]
pub enum NormalizedDomain {}
#[derive(Debug)]
pub enum LocalReceiveMonotonicDomain {}

#[derive(Debug, PartialEq, Eq)]
pub struct Timestamp<Domain> {
    pub ticks: i64,
    pub unit: TimeUnit,
    pub quality: TimeQuality,
    marker: PhantomData<fn() -> Domain>,
}

impl<Domain> Timestamp<Domain> {
    #[must_use]
    pub const fn new(ticks: i64, unit: TimeUnit, quality: TimeQuality) -> Self {
        Self {
            ticks,
            unit,
            quality,
            marker: PhantomData,
        }
    }
}

impl<Domain> Clone for Timestamp<Domain> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Domain> Copy for Timestamp<Domain> {}

pub type ExchangeEventTime = Timestamp<ExchangeEventDomain>;
pub type GatewayReceiveTime = Timestamp<GatewayReceiveDomain>;
pub type NormalizedTime = Timestamp<NormalizedDomain>;
pub type LocalReceiveMonotonic = Timestamp<LocalReceiveMonotonicDomain>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConversionRecord {
    pub offset_ns: i64,
    pub uncertainty_ns: i64,
    pub sample_age_ns: i64,
    pub algorithm_version: u32,
    pub max_sample_age_ns: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConvertedTimestamp<Domain> {
    pub value: Timestamp<Domain>,
    pub record: ConversionRecord,
}

pub fn to_nanoseconds(ticks: i64, unit: TimeUnit) -> Result<i64> {
    rescale(ticks, unit, TimeUnit::Nanoseconds)
}

pub fn rescale(ticks: i64, source: TimeUnit, target: TimeUnit) -> Result<i64> {
    let source_factor = i128::from(source.factor());
    let target_factor = i128::from(target.factor());
    let product = i128::from(ticks) * source_factor;
    if product % target_factor != 0 {
        return Err(time_error(
            ErrorCode::InvalidScale,
            "timestamp rescale would lose precision",
        ));
    }
    narrow(
        product / target_factor,
        "timestamp rescale overflows signed 64-bit range",
    )
}

pub fn convert<TargetDomain, SourceDomain>(
    source: Timestamp<SourceDomain>,
    target: TimeUnit,
    record: ConversionRecord,
) -> Result<ConvertedTimestamp<TargetDomain>> {
    if record.uncertainty_ns < 0
        || record.sample_age_ns < 0
        || record.max_sample_age_ns < 0
        || record.sample_age_ns > record.max_sample_age_ns
    {
        let code = if record.sample_age_ns > record.max_sample_age_ns {
            ErrorCode::StaleSample
        } else {
            ErrorCode::OutOfRange
        };
        return Err(time_error(
            code,
            "invalid or stale timestamp conversion uncertainty",
        ));
    }
    let source_ns = to_nanoseconds(source.ticks, source.unit)?;
    let adjusted =
        i128::from(source_ns) + i128::from(record.offset_ns) + i128::from(record.uncertainty_ns);
    let adjusted = narrow(adjusted, "timestamp conversion exceeds signed range")?;
    let ticks = rescale(adjusted, TimeUnit::Nanoseconds, target)?;
    Ok(ConvertedTimestamp {
        value: Timestamp::new(ticks, target, TimeQuality::Converted),
        record,
    })
}

fn narrow(value: i128, message: &str) -> Result<i64> {
    i64::try_from(value).map_err(|_| time_error(ErrorCode::Overflow, message))
}

fn time_error(code: ErrorCode, message: &str) -> cipher_core::Error {
    make_error(code, ErrorDomain::Time, message, false, "")
}
