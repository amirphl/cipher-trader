use cipher_core::{ErrorCode, ErrorDomain, Result, make_error};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WallClockReading {
    pub unix_ns: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonotonicReading {
    pub nanoseconds: i64,
    pub host_id: u64,
    pub boot_id: u64,
}

#[must_use]
pub const fn compatible(left: MonotonicReading, right: MonotonicReading) -> bool {
    left.host_id == right.host_id && left.boot_id == right.boot_id
}

pub fn elapsed(start: MonotonicReading, end: MonotonicReading) -> Result<i64> {
    if !compatible(start, end) {
        return Err(clock_error(
            ErrorCode::ClockMismatch,
            "monotonic readings belong to different host or boot identities",
        ));
    }
    end.nanoseconds
        .checked_sub(start.nanoseconds)
        .filter(|_| end.nanoseconds >= start.nanoseconds)
        .ok_or_else(|| {
            clock_error(
                ErrorCode::OutOfRange,
                "monotonic reading regressed within the same boot",
            )
        })
}

#[derive(Debug)]
pub struct RealClock {
    host_id: u64,
    boot_id: u64,
}

impl RealClock {
    #[must_use]
    pub const fn new(host_id: u64, boot_id: u64) -> Self {
        Self { host_id, boot_id }
    }

    #[must_use]
    pub fn wall_now(&self) -> WallClockReading {
        let unix_ns = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(duration) => i64::try_from(duration.as_nanos()).unwrap_or(i64::MAX),
            Err(error) => -i64::try_from(error.duration().as_nanos()).unwrap_or(i64::MAX),
        };
        WallClockReading { unix_ns }
    }

    #[must_use]
    pub fn monotonic_now(&self) -> MonotonicReading {
        static ORIGIN: OnceLock<Instant> = OnceLock::new();
        let nanoseconds = i64::try_from(ORIGIN.get_or_init(Instant::now).elapsed().as_nanos())
            .unwrap_or(i64::MAX);
        MonotonicReading {
            nanoseconds,
            host_id: self.host_id,
            boot_id: self.boot_id,
        }
    }
}

#[derive(Debug)]
pub struct SimulatedClock {
    now: AtomicI64,
}

impl SimulatedClock {
    #[must_use]
    pub const fn new(initial_ns: i64) -> Self {
        Self {
            now: AtomicI64::new(initial_ns),
        }
    }

    #[must_use]
    pub fn now_ns(&self) -> i64 {
        self.now.load(Ordering::Acquire)
    }

    pub fn advance_to(&self, next_ns: i64) -> Result<()> {
        self.now
            .try_update(Ordering::AcqRel, Ordering::Acquire, |current| {
                (next_ns >= current).then_some(next_ns)
            })
            .map(|_| ())
            .map_err(|_| {
                clock_error(
                    ErrorCode::OutOfRange,
                    "simulated clock cannot move backwards",
                )
            })
    }
}

fn clock_error(code: ErrorCode, message: &str) -> cipher_core::Error {
    make_error(code, ErrorDomain::Time, message, false, "")
}
