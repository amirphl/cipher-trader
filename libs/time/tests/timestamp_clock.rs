use cipher_core::ErrorCode;
use cipher_time::{
    ConversionRecord, ExchangeEventTime, MonotonicReading, NormalizedDomain, RealClock,
    SimulatedClock, TimeQuality, TimeUnit, compatible, convert, elapsed, rescale,
};

#[test]
fn timestamp_rescales_exactly_and_rejects_overflow_or_precision_loss() {
    assert_eq!(
        rescale(1, TimeUnit::Seconds, TimeUnit::Nanoseconds).unwrap(),
        1_000_000_000
    );
    assert_eq!(
        rescale(1500, TimeUnit::Milliseconds, TimeUnit::Seconds)
            .unwrap_err()
            .code(),
        ErrorCode::InvalidScale
    );
    assert!(rescale(i64::MAX, TimeUnit::Seconds, TimeUnit::Nanoseconds).is_err());
    assert!(rescale(i64::MIN, TimeUnit::Seconds, TimeUnit::Nanoseconds).is_err());
}

#[test]
fn conversion_applies_signed_offset_and_uncertainty() {
    let source = ExchangeEventTime::new(10, TimeUnit::Milliseconds, TimeQuality::SourceDeclared);
    let record = ConversionRecord {
        offset_ns: 5_000_000,
        uncertainty_ns: 200,
        sample_age_ns: 10,
        algorithm_version: 1,
        max_sample_age_ns: 100,
    };
    let converted = convert::<NormalizedDomain, _>(source, TimeUnit::Nanoseconds, record).unwrap();
    assert_eq!(converted.value.ticks, 15_000_200);
    assert_eq!(converted.record.offset_ns, 5_000_000);
    let stale = ConversionRecord {
        offset_ns: 0,
        uncertainty_ns: 0,
        sample_age_ns: 101,
        algorithm_version: 1,
        max_sample_age_ns: 100,
    };
    assert_eq!(
        convert::<NormalizedDomain, _>(source, TimeUnit::Nanoseconds, stale)
            .unwrap_err()
            .code(),
        ErrorCode::StaleSample
    );
}

#[test]
fn clocks_are_monotonic_and_check_identity() {
    let clock = SimulatedClock::new(100);
    assert!(clock.advance_to(99).is_err());
    assert_eq!(clock.now_ns(), 100);
    clock.advance_to(150).unwrap();
    assert_eq!(clock.now_ns(), 150);

    let real = RealClock::new(7, 9);
    let first = real.monotonic_now();
    let second = real.monotonic_now();
    assert!(compatible(first, second));
    assert!(second.nanoseconds >= first.nanoseconds);
    assert!(elapsed(first, second).unwrap() >= 0);
    assert!(!compatible(
        first,
        MonotonicReading {
            nanoseconds: second.nanoseconds,
            host_id: 8,
            boot_id: 7
        }
    ));
    assert!(
        elapsed(
            first,
            MonotonicReading {
                nanoseconds: second.nanoseconds,
                host_id: 7,
                boot_id: 8
            }
        )
        .is_err()
    );
    assert!(
        elapsed(second, first).is_err() && second.nanoseconds != first.nanoseconds
            || second.nanoseconds == first.nanoseconds
    );
}
