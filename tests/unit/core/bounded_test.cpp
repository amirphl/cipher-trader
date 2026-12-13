#include <cipher/core/bounded.hpp>

#include <gtest/gtest.h>

#include <array>
#include <cstddef>

namespace {
TEST(Bounded, QueueReportsFullAndPreservesFifoOrder) {
    cipher::core::BoundedQueue<int, 2> queue;
    EXPECT_TRUE(queue.push(10).has_value());
    EXPECT_TRUE(queue.push(20).has_value());
    EXPECT_FALSE(queue.push(30).has_value());
    EXPECT_EQ(queue.size(), 2U);
    EXPECT_EQ(queue.try_pop(), 10);
    EXPECT_EQ(queue.try_pop(), 20);
    EXPECT_EQ(queue.try_pop(), std::nullopt);
}

TEST(Bounded, BufferRejectsOversizedInputWithoutPartialMutation) {
    cipher::core::BoundedBuffer<4> buffer;
    const std::array<std::byte, 3> initial{std::byte{1}, std::byte{2}, std::byte{3}};
    ASSERT_TRUE(buffer.assign(initial).has_value());
    const std::array<std::byte, 5> excessive{};
    EXPECT_FALSE(buffer.assign(excessive).has_value());
    EXPECT_EQ(buffer.bytes().size(), 3U);
}
}  // namespace
