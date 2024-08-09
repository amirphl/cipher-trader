#pragma once

#include <cipher/core/error.hpp>
#include <cstdint>
#include <string_view>

namespace cipher::time {

struct CivilDate {
    int year;
    int month;
    int day;
    friend bool operator==(const CivilDate&, const CivilDate&) = default;
};

enum class LocalTimePolicy { Reject, EarlierFold, LaterFold };
struct CalendarIdentity {
    std::string_view timezone_name;
    std::string_view timezone_database_version;
    std::string_view calendar_version;
    LocalTimePolicy local_time_policy;
};

[[nodiscard]] cipher::core::Result<std::int64_t> days_from_civil(CivilDate date) noexcept;
[[nodiscard]] cipher::core::Result<CivilDate> civil_from_days(std::int64_t days) noexcept;
[[nodiscard]] cipher::core::Result<std::int64_t> civil_to_unix_nanoseconds(CivilDate date, int hour,
                                                                           int minute, int second,
                                                                           int nanosecond) noexcept;

}  // namespace cipher::time
