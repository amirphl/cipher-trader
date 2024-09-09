#![forbid(unsafe_code)]

mod dispatch;
mod kernels;

pub use dispatch::{CpuFeatures, DispatchPolicy, detect_cpu_features};
pub use kernels::{scalar_dot, scalar_sum, selected_sum};
