#pragma once

#include <array>
#include <cipher/core/error.hpp>
#include <cstdint>
#include <string_view>
#include <utility>

namespace cipher::rng {

struct TransformVersion {
    static constexpr std::string_view Uniform53 = "uniform53/v1";
    static constexpr std::string_view StandardNormal = "box-muller-cos/v1";
};

[[nodiscard]] cipher::core::Result<std::uint64_t> uniform_uint64(std::uint64_t range,
                                                                 std::uint64_t draw) noexcept;
[[nodiscard]] std::pair<double, std::uint64_t> uniform_53(std::uint64_t draw) noexcept;
[[nodiscard]] std::array<double, 2> standard_normal(std::array<std::uint32_t, 4> words) noexcept;

}  // namespace cipher::rng
