use cipher_core::ErrorCode;
use cipher_numeric::{Decimal, MAX_SCALE, Price, Quantity, RoundingMode};

fn decimal(text: &str) -> Decimal {
    Decimal::parse(text).unwrap()
}

#[test]
fn parses_and_formats_canonical_coefficient_scale() {
    assert_eq!(decimal("9223372036854775807").coefficient, i64::MAX);
    assert_eq!(decimal("-9223372036854775808").coefficient, i64::MIN);
    assert_eq!(
        decimal("-9223372036854775808").to_string(),
        "-9223372036854775808"
    );
    assert_eq!(
        decimal("0.125")
            .rescale(2, RoundingMode::HalfEven)
            .unwrap()
            .to_string(),
        "0.12"
    );
    assert_eq!(
        decimal("0.135")
            .rescale(2, RoundingMode::HalfEven)
            .unwrap()
            .to_string(),
        "0.14"
    );
    for invalid in [
        "",
        "1e3",
        "1.",
        "-.5",
        " 1",
        "9223372036854775808",
        "-9223372036854775809",
        "0.0000000000000000000",
    ] {
        assert!(Decimal::parse(invalid).is_err(), "accepted {invalid}");
    }
    assert_eq!(
        Decimal::create(1, MAX_SCALE + 1).unwrap_err().code(),
        ErrorCode::InvalidScale
    );
}

#[test]
fn applies_every_signed_rounding_mode_without_saturation() {
    let cases = [
        ("-0.125", RoundingMode::HalfEven, "-0.12"),
        ("-0.125", RoundingMode::Floor, "-0.13"),
        ("-0.125", RoundingMode::Ceiling, "-0.12"),
        ("-0.125", RoundingMode::Truncation, "-0.12"),
        ("-0.125", RoundingMode::AwayFromZero, "-0.13"),
    ];
    for (text, mode, expected) in cases {
        assert_eq!(
            decimal(text).rescale(2, mode).unwrap().to_string(),
            expected
        );
    }
    assert_eq!(
        decimal("9223372036854775807")
            .checked_add(decimal("1"))
            .unwrap_err()
            .code(),
        ErrorCode::Overflow
    );
    assert!(
        decimal("0.0000000001")
            .checked_multiply(decimal("0.0000000001"))
            .is_err()
    );
    assert_eq!(
        decimal("-1")
            .checked_subtract(decimal("-9223372036854775808"))
            .unwrap()
            .to_string(),
        "9223372036854775807"
    );
    assert!(
        decimal("9223372036854775807")
            .rescale(18, RoundingMode::HalfEven)
            .is_err()
    );
}

#[test]
fn divides_with_wide_intermediates_and_compares_exactly() {
    assert_eq!(
        decimal("1")
            .checked_divide(decimal("3"), 4, RoundingMode::HalfEven)
            .unwrap()
            .to_string(),
        "0.3333"
    );
    assert_eq!(
        decimal("2")
            .checked_divide(decimal("3"), 4, RoundingMode::HalfEven)
            .unwrap()
            .to_string(),
        "0.6667"
    );
    assert_eq!(
        decimal("-2")
            .checked_divide(decimal("3"), 4, RoundingMode::HalfEven)
            .unwrap()
            .to_string(),
        "-0.6667"
    );
    assert_eq!(decimal("1.23").compare(decimal("1.2300")), 0);
    assert_eq!(
        decimal("1")
            .checked_divide(decimal("0"), 2, RoundingMode::HalfEven)
            .unwrap_err()
            .code(),
        ErrorCode::DivisionByZero
    );
    assert_eq!(
        Price {
            value: Decimal {
                coefficient: 15,
                scale: 1
            }
        }
        .value
        .compare(
            Quantity {
                value: Decimal {
                    coefficient: 15,
                    scale: 1
                }
            }
            .value
        ),
        0
    );
}

#[test]
fn rounded_product_keeps_wide_intermediate_until_final_scale() {
    let a = decimal("9.000000000000000000");
    assert_eq!(
        a.multiply_to(a, 2, RoundingMode::HalfEven).unwrap(),
        decimal("81.00")
    );
    assert_eq!(
        decimal("-0.025")
            .multiply_to(decimal("1.0"), 2, RoundingMode::HalfEven)
            .unwrap(),
        decimal("-0.02")
    );
    assert_eq!(
        a.multiply_to(a, 18, RoundingMode::Floor)
            .unwrap_err()
            .code(),
        cipher_core::ErrorCode::Overflow
    );
}
