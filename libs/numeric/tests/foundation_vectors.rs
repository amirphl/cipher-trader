use cipher_numeric::{Decimal, RoundingMode};
use serde_json::Value;

#[test]
fn every_frozen_python_decimal_vector_matches() {
    let document: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/foundation/numeric/v1/decimal.json"
    ))
    .unwrap();
    assert_eq!(document["schema"], "cipher-decimal-vectors/1");
    for vector in document["vectors"].as_array().unwrap() {
        let input = &vector["input"];
        let expected = &vector["expected"];
        let a = Decimal::parse(input["a"].as_str().unwrap());
        let result = if input["op"] == "parse" {
            a.map(|value| value.to_string()).map(|text| (text, None))
        } else {
            a.and_then(|left| {
                let scale = input["scale"].as_u64().unwrap_or(0) as u8;
                let mode = rounding(input["rounding"].as_str().unwrap_or("half_even"));
                if input["op"] == "rescale" {
                    left.rescale(scale, mode)
                } else {
                    let right = Decimal::parse(input["b"].as_str().unwrap())?;
                    match input["op"].as_str().unwrap() {
                        "add" => left.checked_add(right),
                        "subtract" => left.checked_subtract(right),
                        "multiply" => left.checked_multiply(right),
                        "divide" => left.checked_divide(right, scale, mode),
                        operation => panic!("unknown operation {operation}"),
                    }
                }
            })
            .map(|value| (value.to_string(), Some(value)))
        };
        if expected.get("error").is_some() {
            assert!(result.is_err(), "expected error for {input}: {result:?}");
            continue;
        }
        let (text, value) = result.unwrap_or_else(|error| panic!("{input}: {error}"));
        let Some(value) = value else {
            assert_eq!(text, expected["text"].as_str().unwrap(), "{input}");
            continue;
        };
        assert_eq!(
            value.coefficient.to_string(),
            expected["coefficient"].as_str().unwrap(),
            "{input}"
        );
        assert_eq!(
            value.scale,
            expected["scale"].as_u64().unwrap() as u8,
            "{input}"
        );
        assert_eq!(text, expected["text"].as_str().unwrap(), "{input}");
    }
}

fn rounding(value: &str) -> RoundingMode {
    match value {
        "half_even" => RoundingMode::HalfEven,
        "floor" => RoundingMode::Floor,
        "ceiling" => RoundingMode::Ceiling,
        "truncation" => RoundingMode::Truncation,
        "away_from_zero" => RoundingMode::AwayFromZero,
        _ => panic!("unknown rounding mode {value}"),
    }
}
