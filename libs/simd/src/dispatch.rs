use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CpuFeatures {
    pub sse2: bool,
    pub avx2: bool,
    pub avx512: bool,
    pub neon: bool,
}

#[must_use]
pub fn detect_cpu_features() -> CpuFeatures {
    let mut features = CpuFeatures::default();
    #[cfg(target_arch = "x86_64")]
    {
        features.sse2 = std::arch::is_x86_feature_detected!("sse2");
        features.avx2 = std::arch::is_x86_feature_detected!("avx2");
        features.avx512 = std::arch::is_x86_feature_detected!("avx512f");
    }
    #[cfg(target_arch = "aarch64")]
    {
        features.neon = true;
    }
    features
}

#[derive(Clone, Copy, Debug)]
pub struct DispatchPolicy {
    features: CpuFeatures,
    forced_scalar: bool,
}

impl DispatchPolicy {
    #[must_use]
    pub fn create(force_scalar: bool) -> Self {
        static FEATURES: OnceLock<CpuFeatures> = OnceLock::new();
        Self {
            features: *FEATURES.get_or_init(detect_cpu_features),
            forced_scalar: force_scalar,
        }
    }

    #[must_use]
    pub const fn features(&self) -> CpuFeatures {
        self.features
    }

    #[must_use]
    pub const fn forced_scalar(&self) -> bool {
        self.forced_scalar
    }
}
