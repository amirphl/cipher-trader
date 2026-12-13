#include <cipher/simd/kernels.hpp>

#include <algorithm>

namespace cipher::simd {

double scalar_sum(std::span<const double> values) noexcept {
    double sum = 0;
    for (const auto value : values) sum += value;
    return sum;
}

double scalar_dot(std::span<const double> left, std::span<const double> right) noexcept {
    const auto count = std::min(left.size(), right.size());
    double sum = 0;
    for (std::size_t index = 0; index < count; ++index) sum += left[index] * right[index];
    return sum;
}

double selected_sum(std::span<const double> values, const DispatchPolicy& policy) noexcept {
    (void)policy;
    return scalar_sum(values);
}

}  // namespace cipher::simd
