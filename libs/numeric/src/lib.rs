#![forbid(unsafe_code)]

mod decimal;
mod dsp;
mod statistics;

pub use decimal::{Decimal, MAX_SCALE, Money, Price, Quantity, Rate, RoundingMode};
pub use dsp::{fir_filter, rolling_sum};
pub use statistics::{VarianceKind, mean, variance};
