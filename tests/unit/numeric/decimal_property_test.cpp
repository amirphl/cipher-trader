#include <gtest/gtest.h>

#include <cipher/numeric/decimal.hpp>
#include <limits>

namespace {
using namespace cipher::numeric;
using cipher::core::ErrorCode;

TEST(Decimal, ParsesAndFormatsCanonicalCoefficientScale) {
    const auto maximum = Decimal::parse("9223372036854775807");
    ASSERT_TRUE(maximum.has_value());
    EXPECT_EQ(maximum->coefficient, std::numeric_limits<std::int64_t>::max());
    const auto minimum = Decimal::parse("-9223372036854775808");
    ASSERT_TRUE(minimum.has_value());
    EXPECT_EQ(minimum->to_string(), "-9223372036854775808");
    EXPECT_EQ(Decimal::parse("0.125")->rescale(2, RoundingMode::HalfEven)->to_string(), "0.12");
    EXPECT_EQ(Decimal::parse("0.135")->rescale(2, RoundingMode::HalfEven)->to_string(), "0.14");
    for (const auto invalid : {"1e3", "1.", "-.5", " 1", "9223372036854775808"}) {
        EXPECT_FALSE(Decimal::parse(invalid).has_value()) << invalid;
    }
}

TEST(Decimal, AppliesEverySignedRoundingModeWithoutSaturation) {
    struct Case {
        std::string_view text;
        RoundingMode mode;
        std::string_view expected;
    };
    const Case cases[] = {
        {"-0.125", RoundingMode::HalfEven, "-0.12"},
        {"-0.125", RoundingMode::Floor, "-0.13"},
        {"-0.125", RoundingMode::Ceiling, "-0.12"},
        {"-0.125", RoundingMode::Truncation, "-0.12"},
        {"-0.125", RoundingMode::AwayFromZero, "-0.13"},
    };
    for (const auto& item : cases) {
        const auto result = Decimal::parse(item.text)->rescale(2, item.mode);
        ASSERT_TRUE(result.has_value());
        EXPECT_EQ(result->to_string(), item.expected);
    }
    const auto overflow = Decimal::parse("9223372036854775807")->add(*Decimal::parse("1"));
    ASSERT_FALSE(overflow.has_value());
    EXPECT_EQ(overflow.error().code(), ErrorCode::Overflow);
    EXPECT_FALSE(
        Decimal::parse("0.0000000001")->multiply(*Decimal::parse("0.0000000001")).has_value());
    const auto minimum_difference =
        Decimal::parse("-1")->subtract(*Decimal::parse("-9223372036854775808"));
    ASSERT_TRUE(minimum_difference.has_value());
    EXPECT_EQ(minimum_difference->to_string(), "9223372036854775807");
}

TEST(Decimal, DividesWithWiderIntermediatesAndComparesExactly) {
    EXPECT_EQ(
        Decimal::parse("1")->divide(*Decimal::parse("3"), 4, RoundingMode::HalfEven)->to_string(),
        "0.3333");
    EXPECT_EQ(
        Decimal::parse("2")->divide(*Decimal::parse("3"), 4, RoundingMode::HalfEven)->to_string(),
        "0.6667");
    EXPECT_EQ(Decimal::parse("1.23")->compare(*Decimal::parse("1.2300")), 0);
    EXPECT_EQ(
        Decimal::parse("1")->divide(*Decimal::parse("0"), 2, RoundingMode::HalfEven).error().code(),
        ErrorCode::DivisionByZero);
    EXPECT_EQ((Price{{15, 1}}.value.compare(Quantity{{15, 1}}.value)), 0);
}
}  // namespace
