use cipher_time::{CivilDate, civil_from_days, civil_to_unix_nanoseconds, days_from_civil};

#[test]
fn calendar_converts_leap_dates_and_rejects_invalid_dates() {
    assert_eq!(
        days_from_civil(CivilDate {
            year: 1970,
            month: 1,
            day: 1
        })
        .unwrap(),
        0
    );
    assert_eq!(
        days_from_civil(CivilDate {
            year: 2000,
            month: 2,
            day: 29
        })
        .unwrap(),
        11_016
    );
    assert!(
        days_from_civil(CivilDate {
            year: 2023,
            month: 2,
            day: 29
        })
        .is_err()
    );
    assert!(
        days_from_civil(CivilDate {
            year: 2024,
            month: 13,
            day: 1
        })
        .is_err()
    );
    assert_eq!(
        civil_from_days(11_016).unwrap(),
        CivilDate {
            year: 2000,
            month: 2,
            day: 29
        }
    );
    assert!(civil_from_days(i64::MAX).is_err());
}

#[test]
fn utc_civil_conversion_checks_its_range() {
    assert_eq!(
        civil_to_unix_nanoseconds(
            CivilDate {
                year: 2024,
                month: 2,
                day: 29
            },
            12,
            34,
            56,
            7
        )
        .unwrap(),
        1_709_210_096_000_000_007
    );
    assert!(
        civil_to_unix_nanoseconds(
            CivilDate {
                year: 2024,
                month: 2,
                day: 29
            },
            24,
            0,
            0,
            0
        )
        .is_err()
    );
}
