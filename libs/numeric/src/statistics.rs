use cipher_core::{Error, ErrorCode, ErrorDomain, Result, make_error};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarianceKind {
    Population,
    Sample,
}

pub fn mean(values: &[f64]) -> Result<f64> {
    if values.is_empty() {
        return Err(numeric_error(
            ErrorCode::OutOfRange,
            "mean requires at least one value",
        ));
    }
    let mut sum = 0.0;
    for value in values {
        if !value.is_finite() {
            return Err(numeric_error(
                ErrorCode::InvalidArgument,
                "mean rejects nonfinite input",
            ));
        }
        sum += value;
    }
    let result = sum / values.len() as f64;
    if !result.is_finite() {
        return Err(numeric_error(
            ErrorCode::Overflow,
            "mean exceeds double range",
        ));
    }
    Ok(result)
}

pub fn variance(values: &[f64], kind: VarianceKind) -> Result<f64> {
    let average = mean(values)?;
    if kind == VarianceKind::Sample && values.len() < 2 {
        return Err(numeric_error(
            ErrorCode::OutOfRange,
            "sample variance requires at least two values",
        ));
    }
    let squared = values.iter().fold(0.0, |sum, value| {
        let difference = value - average;
        sum + difference * difference
    });
    let divisor = values.len() - usize::from(kind == VarianceKind::Sample);
    let result = squared / divisor as f64;
    if !result.is_finite() {
        return Err(numeric_error(
            ErrorCode::Overflow,
            "variance exceeds double range",
        ));
    }
    Ok(result)
}

fn numeric_error(code: ErrorCode, message: &str) -> Error {
    make_error(code, ErrorDomain::Numeric, message, false, "")
}
