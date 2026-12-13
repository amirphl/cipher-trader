#include <cipher/simd/dispatch.hpp>

namespace cipher::simd {

CpuFeatures detect_cpu_features() noexcept {
    CpuFeatures features;
#if defined(__x86_64__) || defined(_M_X64)
    __builtin_cpu_init();
    features.sse2 = __builtin_cpu_supports("sse2") != 0;
    features.avx2 = __builtin_cpu_supports("avx2") != 0;
    features.avx512 = __builtin_cpu_supports("avx512f") != 0;
#elif defined(__aarch64__) || defined(_M_ARM64)
    features.neon = true;
#endif
    return features;
}

DispatchPolicy DispatchPolicy::create(bool force_scalar) noexcept {
    static const auto cached_features = detect_cpu_features();
    return {cached_features, force_scalar};
}

}  // namespace cipher::simd
