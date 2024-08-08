#pragma once

#include <cipher/simd/dispatch.hpp>

#include <span>

namespace cipher::simd {

double scalar_sum(std::span<const double> values) noexcept;
double scalar_dot(std::span<const double> left, std::span<const double> right) noexcept;
double selected_sum(std::span<const double> values, const DispatchPolicy& policy) noexcept;

}  // namespace cipher::simd
