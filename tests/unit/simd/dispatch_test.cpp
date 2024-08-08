#include <cipher/simd/dispatch.hpp>
#include <cipher/simd/kernels.hpp>

#include <gtest/gtest.h>

#include <vector>

namespace {
TEST(Simd, ScalarReferencesAndCachedPolicyAreDeterministic) {
    const std::vector<double> values{1.0, 2.0, 3.0};
    EXPECT_DOUBLE_EQ(cipher::simd::scalar_sum(values), 6.0);
    EXPECT_DOUBLE_EQ(cipher::simd::scalar_dot(values, values), 14.0);
    const auto first = cipher::simd::DispatchPolicy::create(true);
    const auto second = cipher::simd::DispatchPolicy::create(true);
    EXPECT_EQ(first.features(), second.features());
    EXPECT_TRUE(first.forced_scalar());
    EXPECT_EQ(cipher::simd::selected_sum(values, first), 6.0);
}
}  // namespace
