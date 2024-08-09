#include <cipher/core/wide_integer.hpp>
#include <cipher/time/calendar.hpp>
#include <limits>

namespace cipher::time {
namespace {
bool leap_year(int year) noexcept { return year % 4 == 0 && (year % 100 != 0 || year % 400 == 0); }
}  // namespace

cipher::core::Result<std::int64_t> days_from_civil(CivilDate date) noexcept {
    if (date.year < 1 || date.year > 9999 || date.month < 1 || date.month > 12) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Time,
            "civil date is outside supported year/month range"));
    }
    constexpr int month_days[] = {31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31};
    auto maximum = month_days[date.month - 1];
    if (date.month == 2 && leap_year(date.year)) {
        maximum = 29;
    }
    if (date.day < 1 || date.day > maximum) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Time,
            "civil day is invalid for its month"));
    }
    auto year = static_cast<std::int64_t>(date.year) - (date.month <= 2 ? 1 : 0);
    const auto era = (year >= 0 ? year : year - 399) / 400;
    const auto year_of_era = year - era * 400;
    const auto adjusted_month = date.month + (date.month > 2 ? -3 : 9);
    const auto day_of_year = (153 * adjusted_month + 2) / 5 + date.day - 1;
    const auto day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    return era * 146097 + day_of_era - 719468;
}

cipher::core::Result<CivilDate> civil_from_days(std::int64_t days) noexcept {
    if (days < -719162 || days > 2932896) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Time,
            "day count is outside supported civil range"));
    }
    days += 719468;
    const auto era = (days >= 0 ? days : days - 146096) / 146097;
    const auto day_of_era = days - era * 146097;
    const auto year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
    auto year = year_of_era + era * 400;
    const auto day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    const auto month_prime = (5 * day_of_year + 2) / 153;
    const auto day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    const auto month = month_prime + (month_prime < 10 ? 3 : -9);
    year += month <= 2 ? 1 : 0;
    return CivilDate{static_cast<int>(year), static_cast<int>(month), static_cast<int>(day)};
}

cipher::core::Result<std::int64_t> civil_to_unix_nanoseconds(CivilDate date, int hour, int minute,
                                                             int second, int nanosecond) noexcept {
    if (hour < 0 || hour > 23 || minute < 0 || minute > 59 || second < 0 || second > 59 ||
        nanosecond < 0 || nanosecond >= 1000000000) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Time,
            "UTC time-of-day component is invalid"));
    }
    const auto days = days_from_civil(date);
    if (!days) {
        return cipher::core::unexpected(days.error());
    }
    const auto value =
        static_cast<cipher::core::WideInt>(*days) * 86400 + hour * 3600 + minute * 60 + second;
    const auto nanoseconds = value * 1000000000 + nanosecond;
    if (nanoseconds < std::numeric_limits<std::int64_t>::min() ||
        nanoseconds > std::numeric_limits<std::int64_t>::max()) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::Overflow, cipher::core::ErrorDomain::Time,
            "UTC civil timestamp exceeds signed nanosecond range"));
    }
    return static_cast<std::int64_t>(nanoseconds);
}

}  // namespace cipher::time
