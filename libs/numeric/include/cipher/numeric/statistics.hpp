#pragma once

#include <cipher/core/error.hpp>

#include <span>

namespace cipher::numeric {

enum class VarianceKind { Population, Sample };
cipher::core::Result<double> mean(std::span<const double> values) noexcept;
cipher::core::Result<double> variance(std::span<const double> values, VarianceKind kind) noexcept;

}  // namespace cipher::numeric
