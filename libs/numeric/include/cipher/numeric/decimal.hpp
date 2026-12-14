#pragma once

#include <cipher/core/error.hpp>
#include <cstdint>
#include <string>
#include <string_view>

namespace cipher::numeric {

inline constexpr std::uint8_t kMaxScale = 18;

enum class RoundingMode { HalfEven, Floor, Ceiling, Truncation, AwayFromZero };

struct Decimal {
    std::int64_t coefficient;
    std::uint8_t scale;

    static cipher::core::Result<Decimal> parse(std::string_view text) noexcept;
    static cipher::core::Result<Decimal> create(std::int64_t coefficient,
                                                std::uint8_t scale) noexcept;
    [[nodiscard]] std::string to_string() const;
    [[nodiscard]] cipher::core::Result<Decimal> rescale(std::uint8_t target_scale,
                                                        RoundingMode mode) const noexcept;
    [[nodiscard]] cipher::core::Result<Decimal> add(Decimal other) const noexcept;
    [[nodiscard]] cipher::core::Result<Decimal> subtract(Decimal other) const noexcept;
    [[nodiscard]] cipher::core::Result<Decimal> multiply(Decimal other) const noexcept;
    [[nodiscard]] cipher::core::Result<Decimal> divide(Decimal divisor, std::uint8_t result_scale,
                                                       RoundingMode mode) const noexcept;
    [[nodiscard]] int compare(Decimal other) const noexcept;
};

struct Price {
    Decimal value;
};
struct Quantity {
    Decimal value;
};
struct Money {
    Decimal value;
};
struct Rate {
    Decimal value;
};

}  // namespace cipher::numeric
