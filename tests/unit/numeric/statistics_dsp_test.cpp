#include <cipher/numeric/dsp.hpp>
#include <cipher/numeric/statistics.hpp>

#include <gtest/gtest.h>

#include <array>
#include <limits>
#include <vector>

namespace {
using namespace cipher::numeric;

TEST(Statistics, ComputesMeanAndPopulationSampleVariance) {
    const std::vector<double> values{1.0, 2.0, 3.0};
    EXPECT_DOUBLE_EQ(mean(values).value(), 2.0);
    EXPECT_DOUBLE_EQ(variance(values, VarianceKind::Population).value(), 2.0 / 3.0);
    EXPECT_DOUBLE_EQ(variance(values, VarianceKind::Sample).value(), 1.0);
    EXPECT_FALSE(mean({}).has_value());
    const std::array nonfinite{1.0, std::numeric_limits<double>::infinity()};
    EXPECT_FALSE(mean(nonfinite).has_value());
}

TEST(Dsp, ProducesReferenceRollingSumAndFirOutput) {
    const std::vector<double> input{1.0, 2.0, 3.0, 4.0};
    const auto rolling = rolling_sum(input, 3);
    ASSERT_TRUE(rolling.has_value());
    EXPECT_EQ(*rolling, (std::vector<double>{6.0, 9.0}));
    const std::array coefficients{1.0, 1.0};
    const auto filtered = fir_filter(input, coefficients);
    ASSERT_TRUE(filtered.has_value());
    EXPECT_EQ(*filtered, (std::vector<double>{1.0, 3.0, 5.0, 7.0}));
    EXPECT_FALSE(rolling_sum(input, 0).has_value());
    EXPECT_FALSE(fir_filter(input, {}).has_value());
}
}  // namespace
