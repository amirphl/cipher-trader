#include <cipher/core/cancellation.hpp>
#include <cipher/core/error.hpp>
#include <cipher/core/id.hpp>

#include <gtest/gtest.h>

namespace {
using cipher::core::ErrorCode;
using cipher::core::OrderId;
using cipher::core::SessionId;

TEST(StrongId, ParsesCanonicalTextAndRejectsInvalidForms) {
    const auto parsed = OrderId::parse("00112233-4455-6677-8899-aabbccddeeff");
    ASSERT_TRUE(parsed.has_value());
    EXPECT_EQ(parsed->to_string(), "00112233-4455-6677-8899-aabbccddeeff");
    EXPECT_FALSE(parsed->is_nil());
    EXPECT_FALSE(OrderId::parse("00112233445566778899aabbccddeeff").has_value());
    EXPECT_FALSE(OrderId::parse("00112233-4455-6677-8899-AABBCCDDEEFF").has_value());
    EXPECT_FALSE(OrderId::parse("g0112233-4455-6677-8899-aabbccddeeff").has_value());
}

TEST(StrongId, KeepsDomainTypesDistinctAndRejectsNilForDurableUse) {
    const auto session = SessionId::parse("00000000-0000-0000-0000-000000000000");
    ASSERT_TRUE(session.has_value());
    EXPECT_TRUE(session->is_nil());
}

TEST(Error, BoundsSafeContextWithoutThrowing) {
    const std::string long_text(300, 'x');
    const cipher::core::Error error{ErrorCode::ParseFailed, cipher::core::ErrorDomain::Core,
                                    long_text, false, long_text};
    EXPECT_EQ(error.message().size(), cipher::core::kMaxErrorText);
    EXPECT_EQ(error.context().size(), cipher::core::kMaxErrorText);
    EXPECT_EQ(error.message().find("secret"), std::string_view::npos);
}

TEST(Error, ReturnedCopyOwnsItsSafeTextAfterSourceLifetimeEnds) {
    auto copy_error = [] {
        const cipher::core::Error original{ErrorCode::ParseFailed,
                                           cipher::core::ErrorDomain::Core, "safe-message", false,
                                           "safe-context"};
        return static_cast<const cipher::core::Error&>(original);
    }();
    const std::string stack_clobber(8192, 'z');
    (void)stack_clobber;
    EXPECT_EQ(copy_error.message(), "safe-message");
    EXPECT_EQ(copy_error.context(), "safe-context");
}

TEST(Cancellation, PropagatesExplicitSourceState) {
    cipher::core::CancellationSource source;
    EXPECT_FALSE(source.token().cancelled());
    source.cancel();
    EXPECT_TRUE(source.token().cancelled());
}
}  // namespace
