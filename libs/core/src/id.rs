use crate::{ErrorCode, ErrorDomain, Result, make_error};
use std::fmt;
use std::marker::PhantomData;

pub struct StrongId<Tag> {
    bytes: [u8; 16],
    marker: PhantomData<fn() -> Tag>,
}

impl<Tag> StrongId<Tag> {
    pub fn parse(text: &str) -> Result<Self> {
        if text.len() != 36 {
            return Err(make_error(
                ErrorCode::ParseFailed,
                ErrorDomain::Core,
                "strong ID must contain 36 canonical characters",
                false,
                "",
            ));
        }
        let mut bytes = [0_u8; 16];
        let mut output = 0;
        let raw = text.as_bytes();
        let mut index = 0;
        while index < raw.len() {
            if matches!(index, 8 | 13 | 18 | 23) {
                if raw[index] != b'-' {
                    return Err(parse_error("strong ID hyphen is misplaced"));
                }
                index += 1;
                continue;
            }
            let high = nibble(raw[index])
                .ok_or_else(|| parse_error("strong ID requires lowercase hexadecimal"))?;
            let low = nibble(raw[index + 1])
                .ok_or_else(|| parse_error("strong ID requires lowercase hexadecimal"))?;
            bytes[output] = (high << 4) | low;
            output += 1;
            index += 2;
        }
        Ok(Self {
            bytes,
            marker: PhantomData,
        })
    }

    #[must_use]
    pub const fn bytes(&self) -> &[u8; 16] {
        &self.bytes
    }

    #[must_use]
    pub fn is_nil(&self) -> bool {
        self.bytes == [0; 16]
    }
}

impl<Tag> Clone for StrongId<Tag> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Tag> Copy for StrongId<Tag> {}

impl<Tag> PartialEq for StrongId<Tag> {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl<Tag> Eq for StrongId<Tag> {}

impl<Tag> Ord for StrongId<Tag> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.bytes.cmp(&other.bytes)
    }
}

impl<Tag> PartialOrd for StrongId<Tag> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<Tag> std::hash::Hash for StrongId<Tag> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl<Tag> fmt::Display for StrongId<Tag> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, byte) in self.bytes.iter().enumerate() {
            if matches!(index, 4 | 6 | 8 | 10) {
                formatter.write_str("-")?;
            }
            write!(formatter, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl<Tag> fmt::Debug for StrongId<Tag> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

fn nibble(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        _ => None,
    }
}

fn parse_error(message: &str) -> crate::Error {
    make_error(
        ErrorCode::ParseFailed,
        ErrorDomain::Core,
        message,
        false,
        "",
    )
}

macro_rules! id_types {
    ($($tag:ident => $alias:ident),+ $(,)?) => {
        $(
            pub enum $tag {}
            pub type $alias = StrongId<$tag>;
        )+
    };
}

id_types! {
    SessionTag => SessionId,
    StrategyTag => StrategyId,
    PluginTag => PluginId,
    VenueTag => VenueId,
    AssetTag => AssetId,
    ReservationTag => ReservationId,
    AccountTag => AccountId,
    InstrumentTag => InstrumentId,
    OrderTag => OrderId,
    FillTag => FillId,
    TradeTag => TradeId,
    JobTag => JobId,
    DatasetTag => DatasetId,
    TransactionTag => TransactionId,
    RequestTag => RequestId,
    CorrelationTag => CorrelationId,
}
