#include <cipher/rng/transform.hpp>

#include <cmath>
#include <numbers>

namespace cipher::rng {

cipher::core::Result<std::uint64_t> uniform_uint64(std::uint64_t range,
                                                   std::uint64_t draw) noexcept {
    if (range == 0) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Rng,
            "uniform integer range must be positive"));
    }
    const auto threshold = static_cast<std::uint64_t>(-range) % range;
    if (draw < threshold) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Rng,
            "random draw falls in rejection region"));
    }
    return draw % range;
}

std::pair<double, std::uint64_t> uniform_53(std::uint64_t draw) noexcept {
    const auto mantissa = draw >> 11U;
    return {static_cast<double>(mantissa) / 9007199254740992.0, draw};
}

std::array<double, 2> standard_normal(std::array<std::uint32_t, 4> words) noexcept {
    const auto first = static_cast<std::uint64_t>(words[0]) |
                       (static_cast<std::uint64_t>(words[1]) << 32U);
    const auto second = static_cast<std::uint64_t>(words[2]) |
                        (static_cast<std::uint64_t>(words[3]) << 32U);
    const auto u1 = (static_cast<double>(first >> 11U) + 0.5) / 9007199254740992.0;
    const auto u2 = uniform_53(second).first;
    const auto radius = std::sqrt(-2.0 * std::log(u1));
    const auto angle = 2.0 * std::numbers::pi * u2;
    return {radius * std::cos(angle), radius * std::sin(angle)};
}

}  // namespace cipher::rng
