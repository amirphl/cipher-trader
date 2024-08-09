#include <gtest/gtest.h>

#include <cipher/time/calendar.hpp>

namespace {
using namespace cipher::time;

TEST(Calendar, ConvertsLeapDatesAndRejectsInvalidCivilDates) {
    const auto epoch = days_from_civil({1970, 1, 1});
    ASSERT_TRUE(epoch.has_value());
    EXPECT_EQ(*epoch, 0);
    EXPECT_EQ(days_from_civil({2000, 2, 29}), 11016);
    EXPECT_FALSE(days_from_civil({2023, 2, 29}).has_value());
    EXPECT_FALSE(days_from_civil({2024, 13, 1}).has_value());
    const auto round_trip = civil_from_days(11016);
    ASSERT_TRUE(round_trip.has_value());
    EXPECT_EQ(round_trip->year, 2000);
    EXPECT_EQ(round_trip->month, 2);
    EXPECT_EQ(round_trip->day, 29);
}

TEST(Calendar, ConvertsUtcCivilTimeWithCheckedRange) {
    const auto timestamp = civil_to_unix_nanoseconds({2024, 2, 29}, 12, 34, 56, 7);
    ASSERT_TRUE(timestamp.has_value());
    EXPECT_EQ(*timestamp, 1709210096000000007LL);
    EXPECT_FALSE(civil_to_unix_nanoseconds({2024, 2, 29}, 24, 0, 0, 0).has_value());
}
}  // namespace
