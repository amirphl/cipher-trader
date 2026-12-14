#pragma once

namespace cipher::simd {

struct CpuFeatures {
    bool sse2 = false;
    bool avx2 = false;
    bool avx512 = false;
    bool neon = false;
    friend bool operator==(const CpuFeatures&, const CpuFeatures&) = default;
};

[[nodiscard]] CpuFeatures detect_cpu_features() noexcept;

class DispatchPolicy {
   public:
    static DispatchPolicy create(bool force_scalar) noexcept;
    [[nodiscard]] CpuFeatures features() const noexcept { return features_; }
    [[nodiscard]] bool forced_scalar() const noexcept { return forced_scalar_; }

   private:
    DispatchPolicy(CpuFeatures features, bool forced_scalar) noexcept
        : features_(features), forced_scalar_(forced_scalar) {}
    CpuFeatures features_;
    bool forced_scalar_;
};

}  // namespace cipher::simd
