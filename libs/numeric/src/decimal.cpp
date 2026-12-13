#include <cipher/core/wide_integer.hpp>
#include <cipher/numeric/decimal.hpp>

#include <algorithm>
#include <limits>

namespace cipher::numeric {
namespace {
cipher::core::WideInt power_of_ten(int exponent) noexcept {
    cipher::core::WideInt result = 1;
    for (int index = 0; index < exponent; ++index) {
        result *= 10;
    }
    return result;
}

cipher::core::Error decimal_error(cipher::core::ErrorCode code,
                                  std::string_view message) noexcept {
    return cipher::core::make_error(code, cipher::core::ErrorDomain::Numeric, message);
}

cipher::core::Result<std::int64_t> narrow(cipher::core::WideInt value) noexcept {
    if (value < std::numeric_limits<std::int64_t>::min() ||
        value > std::numeric_limits<std::int64_t>::max()) {
        return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::Overflow,
                                              "decimal coefficient overflow"));
    }
    return static_cast<std::int64_t>(value);
}

cipher::core::WideInt round_quotient(cipher::core::WideInt numerator, cipher::core::WideInt denominator,
                        RoundingMode mode) noexcept {
    const bool negative = (numerator < 0) != (denominator < 0);
    const auto abs_numerator = numerator < 0 ? -numerator : numerator;
    const auto abs_denominator = denominator < 0 ? -denominator : denominator;
    auto quotient = abs_numerator / abs_denominator;
    const auto remainder = abs_numerator % abs_denominator;
    if (remainder != 0) {
        switch (mode) {
            case RoundingMode::HalfEven:
                if (remainder * 2 > abs_denominator ||
                    (remainder * 2 == abs_denominator && quotient % 2 == 1)) {
                    ++quotient;
                }
                break;
            case RoundingMode::Floor:
                if (negative) ++quotient;
                break;
            case RoundingMode::Ceiling:
                if (!negative) ++quotient;
                break;
            case RoundingMode::Truncation: break;
            case RoundingMode::AwayFromZero: ++quotient; break;
        }
    }
    return negative ? -quotient : quotient;
}
}  // namespace

cipher::core::Result<Decimal> Decimal::parse(std::string_view text) noexcept {
    if (text.empty()) {
        return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::ParseFailed,
                                              "decimal is empty"));
    }
    std::size_t index = 0;
    bool negative = false;
    if (text[index] == '-') {
        negative = true;
        ++index;
    }
    if (index >= text.size() || text[index] == '.') {
        return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::ParseFailed,
                                              "decimal requires digits before decimal point"));
    }
    cipher::core::WideUnsigned magnitude = 0;
    int scale = 0;
    bool point = false;
    bool any_fraction = false;
    for (; index < text.size(); ++index) {
        const auto character = text[index];
        if (character == '.' && !point) {
            point = true;
            continue;
        }
        if (character < '0' || character > '9') {
            return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::ParseFailed,
                                                  "decimal contains a non-digit character"));
        }
        magnitude = magnitude * 10 + static_cast<unsigned int>(character - '0');
        if (point) {
            ++scale;
            any_fraction = true;
        }
        if (scale > kMaxScale) {
            return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::InvalidScale,
                                                  "decimal scale exceeds 18"));
        }
    }
    if (!any_fraction && point) {
        return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::ParseFailed,
                                              "decimal point requires fractional digits"));
    }
    const auto limit = negative ? (static_cast<cipher::core::WideUnsigned>(1) << 63U)
                                : static_cast<cipher::core::WideUnsigned>(
                                      std::numeric_limits<std::int64_t>::max());
    if (magnitude > limit) {
        return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::Overflow,
                                              "decimal coefficient exceeds int64 range"));
    }
    if (negative && magnitude == (static_cast<cipher::core::WideUnsigned>(1) << 63U)) {
        return Decimal{std::numeric_limits<std::int64_t>::min(), static_cast<std::uint8_t>(scale)};
    }
    const auto coefficient = static_cast<std::int64_t>(magnitude);
    return Decimal{negative ? -coefficient : coefficient, static_cast<std::uint8_t>(scale)};
}

cipher::core::Result<Decimal> Decimal::create(std::int64_t coefficient,
                                              std::uint8_t scale) noexcept {
    if (scale > kMaxScale) {
        return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::InvalidScale,
                                              "decimal scale exceeds 18"));
    }
    return Decimal{coefficient, scale};
}

std::string Decimal::to_string() const {
    const auto negative = coefficient < 0;
    const auto magnitude = static_cast<cipher::core::WideUnsigned>(negative ? -static_cast<cipher::core::WideInt>(coefficient)
                                                                   : coefficient);
    std::string digits = "0";
    if (magnitude != 0) {
        digits.clear();
        auto value = magnitude;
        while (value != 0) {
            digits.push_back(static_cast<char>('0' + value % 10));
            value /= 10;
        }
        std::reverse(digits.begin(), digits.end());
    }
    if (scale != 0) {
        if (digits.size() <= scale) {
            digits.insert(0, scale - digits.size() + 1, '0');
        }
        digits.insert(digits.size() - scale, 1, '.');
    }
    if (negative) {
        digits.insert(digits.begin(), '-');
    }
    return digits;
}

cipher::core::Result<Decimal> Decimal::rescale(std::uint8_t target_scale,
                                               RoundingMode mode) const noexcept {
    if (target_scale > kMaxScale) {
        return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::InvalidScale,
                                              "target scale exceeds 18"));
    }
    if (target_scale >= scale) {
        const auto value = static_cast<cipher::core::WideInt>(coefficient) * power_of_ten(target_scale - scale);
        const auto narrowed = narrow(value);
        if (!narrowed) return cipher::core::unexpected(narrowed.error());
        return Decimal{*narrowed, target_scale};
    }
    const auto value = round_quotient(coefficient, power_of_ten(scale - target_scale), mode);
    return narrow(value).transform(
        [target_scale](std::int64_t narrowed) { return Decimal{narrowed, target_scale}; });
}

cipher::core::Result<Decimal> Decimal::add(Decimal other) const noexcept {
    const auto common_scale = std::max(scale, other.scale);
    const auto left = static_cast<cipher::core::WideInt>(coefficient) * power_of_ten(common_scale - scale);
    const auto right = static_cast<cipher::core::WideInt>(other.coefficient) * power_of_ten(common_scale - other.scale);
    const auto value = narrow(left + right);
    if (!value) return cipher::core::unexpected(value.error());
    return Decimal{*value, common_scale};
}

cipher::core::Result<Decimal> Decimal::subtract(Decimal other) const noexcept {
    const auto common_scale = std::max(scale, other.scale);
    const auto left = static_cast<cipher::core::WideInt>(coefficient) * power_of_ten(common_scale - scale);
    const auto right = static_cast<cipher::core::WideInt>(other.coefficient) * power_of_ten(common_scale - other.scale);
    const auto value = narrow(left - right);
    if (!value) return cipher::core::unexpected(value.error());
    return Decimal{*value, common_scale};
}

cipher::core::Result<Decimal> Decimal::multiply(Decimal other) const noexcept {
    const auto result_scale = static_cast<unsigned int>(scale) + other.scale;
    if (result_scale > kMaxScale) {
        return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::InvalidScale,
                                              "exact product scale exceeds 18"));
    }
    const auto value = narrow(static_cast<cipher::core::WideInt>(coefficient) * other.coefficient);
    if (!value) return cipher::core::unexpected(value.error());
    return Decimal{*value, static_cast<std::uint8_t>(result_scale)};
}

cipher::core::Result<Decimal> Decimal::divide(Decimal divisor, std::uint8_t result_scale,
                                              RoundingMode mode) const noexcept {
    if (divisor.coefficient == 0) {
        return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::DivisionByZero,
                                              "decimal division by zero"));
    }
    if (result_scale > kMaxScale) {
        return cipher::core::unexpected(decimal_error(cipher::core::ErrorCode::InvalidScale,
                                              "result scale exceeds 18"));
    }
    const auto numerator_power = static_cast<int>(result_scale) + divisor.scale;
    const auto denominator_power = static_cast<int>(scale);
    cipher::core::WideInt numerator = coefficient;
    cipher::core::WideInt denominator = divisor.coefficient;
    if (numerator_power >= denominator_power) {
        numerator *= power_of_ten(numerator_power - denominator_power);
    } else {
        denominator *= power_of_ten(denominator_power - numerator_power);
    }
    return narrow(round_quotient(numerator, denominator, mode)).transform(
        [result_scale](std::int64_t value) { return Decimal{value, result_scale}; });
}

int Decimal::compare(Decimal other) const noexcept {
    const auto common_scale = std::max(scale, other.scale);
    const auto left = static_cast<cipher::core::WideInt>(coefficient) * power_of_ten(common_scale - scale);
    const auto right = static_cast<cipher::core::WideInt>(other.coefficient) * power_of_ten(common_scale - other.scale);
    return left < right ? -1 : (left > right ? 1 : 0);
}

}  // namespace cipher::numeric
