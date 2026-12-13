#include <cipher/time/clock.hpp>
#include <cipher/time/timestamp.hpp>

#include <gtest/gtest.h>

#include <limits>

namespace {
using namespace cipher::time;

TEST(Timestamp, RescalesExactlyAndRejectsOverflowOrPrecisionLoss) {
    EXPECT_EQ(rescale(1, TimeUnit::Seconds, TimeUnit::Nanoseconds), 1000000000);
    EXPECT_EQ(rescale(1500, TimeUnit::Milliseconds, TimeUnit::Seconds).error().code(),
              cipher::core::ErrorCode::InvalidScale);
    EXPECT_FALSE(rescale(std::numeric_limits<std::int64_t>::max(), TimeUnit::Seconds,
                         TimeUnit::Nanoseconds).has_value());
}

TEST(Timestamp, AppliesOffsetAndUncertaintyWithoutClampingNegativeLatency) {
    const ExchangeEventTime source{10, TimeUnit::Milliseconds, TimeQuality::SourceDeclared};
    const ConversionRecord conversion{5'000'000, 200, 10, 1, 100};
    const auto converted = convert<NormalizedTime>(source, TimeUnit::Nanoseconds, conversion);
    ASSERT_TRUE(converted.has_value());
    EXPECT_EQ(converted->value.ticks, 15'000'200);
    EXPECT_EQ(converted->record.offset_ns, 5'000'000);
    const ConversionRecord stale{0, 0, 101, 1, 100};
    EXPECT_EQ(convert<NormalizedTime>(source, TimeUnit::Nanoseconds, stale).error().code(),
              cipher::core::ErrorCode::StaleSample);
}

TEST(Clocks, SimulatedClockNeverMovesBackwardsAndWallJumpsDoNotMoveMonotonic) {
    SimulatedClock clock(100);
    EXPECT_FALSE(clock.advance_to(99).has_value());
    EXPECT_EQ(clock.now_ns(), 100);
    EXPECT_TRUE(clock.advance_to(150).has_value());
    EXPECT_EQ(clock.now_ns(), 150);

    RealClock real{7, 9};
    const auto first = real.monotonic_now();
    const auto second = real.monotonic_now();
    EXPECT_TRUE(compatible(first, second));
    EXPECT_GE(second.nanoseconds, first.nanoseconds);
    EXPECT_FALSE(compatible(first, MonotonicReading{second.nanoseconds, 8, 7}));
    EXPECT_FALSE(elapsed(first, MonotonicReading{second.nanoseconds, 7, 8}).has_value());
}
}  // namespace
