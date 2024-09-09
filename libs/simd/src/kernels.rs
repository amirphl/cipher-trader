use crate::DispatchPolicy;

#[must_use]
pub fn scalar_sum(values: &[f64]) -> f64 {
    values.iter().sum()
}

#[must_use]
pub fn scalar_dot(left: &[f64], right: &[f64]) -> f64 {
    left.iter()
        .zip(right)
        .map(|(left, right)| left * right)
        .sum()
}

#[must_use]
pub fn selected_sum(values: &[f64], _policy: &DispatchPolicy) -> f64 {
    scalar_sum(values)
}
