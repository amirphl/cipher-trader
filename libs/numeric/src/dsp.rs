use cipher_core::{Error, ErrorCode, ErrorDomain, Result, make_error};

pub fn rolling_sum(input: &[f64], window: usize) -> Result<Vec<f64>> {
    if window == 0 || window > input.len() {
        return Err(numeric_error(
            ErrorCode::OutOfRange,
            "rolling sum window is empty or exceeds input",
        ));
    }
    let mut current = 0.0;
    for value in &input[..window] {
        if !value.is_finite() {
            return Err(numeric_error(
                ErrorCode::InvalidArgument,
                "rolling sum rejects nonfinite input",
            ));
        }
        current += value;
    }
    let mut output = Vec::with_capacity(input.len() - window + 1);
    output.push(current);
    for index in window..input.len() {
        if !input[index].is_finite() {
            return Err(numeric_error(
                ErrorCode::InvalidArgument,
                "rolling sum rejects nonfinite input",
            ));
        }
        current += input[index] - input[index - window];
        output.push(current);
    }
    Ok(output)
}

pub fn fir_filter(input: &[f64], coefficients: &[f64]) -> Result<Vec<f64>> {
    if coefficients.is_empty() {
        return Err(numeric_error(
            ErrorCode::OutOfRange,
            "FIR filter requires at least one coefficient",
        ));
    }
    let mut output = vec![0.0; input.len()];
    for (index, output_value) in output.iter_mut().enumerate() {
        if !input[index].is_finite() {
            return Err(numeric_error(
                ErrorCode::InvalidArgument,
                "FIR filter rejects nonfinite input",
            ));
        }
        for tap in 0..=index.min(coefficients.len() - 1) {
            if !coefficients[tap].is_finite() {
                return Err(numeric_error(
                    ErrorCode::InvalidArgument,
                    "FIR filter rejects nonfinite coefficients",
                ));
            }
            *output_value += input[index - tap] * coefficients[tap];
        }
    }
    Ok(output)
}

fn numeric_error(code: ErrorCode, message: &str) -> Error {
    make_error(code, ErrorDomain::Numeric, message, false, "")
}
