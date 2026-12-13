#include <cipher/rng/philox.hpp>
#include <cipher/rng/stream.hpp>
#include <cipher/rng/transform.hpp>

#include <gtest/gtest.h>

#include <cmath>
#include <limits>

namespace {
using namespace cipher::rng;

TEST(Philox, MatchesPublishedAllZeroKnownAnswer) {
    const auto output = Philox4x32_10::draw({0, 0, 0, 0}, {0, 0});
    EXPECT_EQ(output[0], 0x6627e8d5U);
    EXPECT_EQ(output[1], 0xe169c58dU);
    EXPECT_EQ(output[2], 0xbc57ac4cU);
    EXPECT_EQ(output[3], 0x9b00dbd8U);
}

TEST(AddressableStream, IndexedAccessIsIndependentOfCursorScheduling) {
    const StreamKey key{42, "experiment", "trial", "fill-model"};
    AddressableStream first(key);
    AddressableStream second(key);
    EXPECT_EQ(first.at(0).value(), second.at(0).value());
    (void)first.at(100);
    const auto cursor = second.cursor(100);
    EXPECT_EQ(cursor.value(), first.at(100).value());
    EXPECT_NE(AddressableStream({42, "experiment", "trial", "other"}).at(0).value(),
              first.at(0).value());
    EXPECT_EQ(first.at(0x100000000ULL).value(),
              AddressableStream(key).at(0x100000000ULL).value());
}

TEST(Transforms, FreezesUniformAndBoxMullerVersionsAndValidatesRange) {
    const auto words = Philox4x32_10::draw({7, 0, 0, 0}, {1, 2});
    EXPECT_EQ(TransformVersion::Uniform53, "uniform53/v1");
    EXPECT_EQ(uniform_53(words[0]).second, words[0]);
    const auto uniform = uniform_uint64(0x8000000000000000ULL, words[0]);
    ASSERT_TRUE(uniform.has_value());
    EXPECT_LT(*uniform, 0x8000000000000000ULL);
    EXPECT_FALSE(uniform_uint64(0, words[0]).has_value());
    const auto normal = standard_normal(words);
    EXPECT_TRUE(std::isfinite(normal[0]));
    EXPECT_TRUE(std::isfinite(normal[1]));
}
}  // namespace
