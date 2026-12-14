#include <cipher/numeric/statistics.hpp>
#include <cmath>

namespace cipher::numeric {

cipher::core::Result<double> mean(std::span<const double> values) noexcept {
    if (values.empty()) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Numeric,
            "mean requires at least one value"));
    }
    long double sum = 0;
    for (const auto value : values) {
        if (!std::isfinite(value)) {
            return cipher::core::unexpected(cipher::core::make_error(
                cipher::core::ErrorCode::InvalidArgument, cipher::core::ErrorDomain::Numeric,
                "mean rejects nonfinite input"));
        }
        sum += value;
    }
    const auto result = static_cast<double>(sum / values.size());
    if (!std::isfinite(result)) {
        return cipher::core::unexpected(cipher::core::make_error(cipher::core::ErrorCode::Overflow,
                                                                 cipher::core::ErrorDomain::Numeric,
                                                                 "mean exceeds double range"));
    }
    return result;
}

cipher::core::Result<double> variance(std::span<const double> values, VarianceKind kind) noexcept {
    const auto average = mean(values);
    if (!average) return cipher::core::unexpected(average.error());
    if (kind == VarianceKind::Sample && values.size() < 2) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Numeric,
            "sample variance requires at least two values"));
    }
    long double squared = 0;
    for (const auto value : values) {
        const auto difference = static_cast<long double>(value) - *average;
        squared += difference * difference;
    }
    const auto divisor = values.size() - (kind == VarianceKind::Sample ? 1 : 0);
    const auto result = static_cast<double>(squared / divisor);
    if (!std::isfinite(result)) {
        return cipher::core::unexpected(cipher::core::make_error(cipher::core::ErrorCode::Overflow,
                                                                 cipher::core::ErrorDomain::Numeric,
                                                                 "variance exceeds double range"));
    }
    return result;
}

}  // namespace cipher::numeric
