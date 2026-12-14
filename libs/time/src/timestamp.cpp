#include <cipher/core/wide_integer.hpp>
#include <cipher/time/timestamp.hpp>
#include <limits>

namespace cipher::time {
namespace {
std::int64_t unit_factor(TimeUnit unit) noexcept {
    switch (unit) {
        case TimeUnit::Seconds:
            return 1000000000;
        case TimeUnit::Milliseconds:
            return 1000000;
        case TimeUnit::Microseconds:
            return 1000;
        case TimeUnit::Nanoseconds:
            return 1;
    }
    return 0;
}
}  // namespace

cipher::core::Result<std::int64_t> to_nanoseconds(std::int64_t ticks, TimeUnit unit) noexcept {
    return rescale(ticks, unit, TimeUnit::Nanoseconds);
}

cipher::core::Result<std::int64_t> rescale(std::int64_t ticks, TimeUnit source,
                                           TimeUnit target) noexcept {
    const auto source_factor = unit_factor(source);
    const auto target_factor = unit_factor(target);
    if (source_factor == 0 || target_factor == 0) {
        return cipher::core::unexpected(
            cipher::core::make_error(cipher::core::ErrorCode::InvalidScale,
                                     cipher::core::ErrorDomain::Time, "unknown timestamp unit"));
    }
    const auto product = static_cast<cipher::core::WideInt>(ticks) * source_factor;
    if (product % target_factor != 0) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::InvalidScale, cipher::core::ErrorDomain::Time,
            "timestamp rescale would lose precision"));
    }
    const auto value = product / target_factor;
    if (value < std::numeric_limits<std::int64_t>::min() ||
        value > std::numeric_limits<std::int64_t>::max()) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::Overflow, cipher::core::ErrorDomain::Time,
            "timestamp rescale overflows signed 64-bit range"));
    }
    return static_cast<std::int64_t>(value);
}

}  // namespace cipher::time
