#pragma once

#include <cipher/core/error.hpp>

#include <span>
#include <vector>

namespace cipher::numeric {

cipher::core::Result<std::vector<double>> rolling_sum(std::span<const double> input,
                                                      std::size_t window);
cipher::core::Result<std::vector<double>> fir_filter(std::span<const double> input,
                                                     std::span<const double> coefficients);

}  // namespace cipher::numeric
