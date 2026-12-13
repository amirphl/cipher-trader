#include <cipher/security/artifact.hpp>
#include <cipher/security/secret.hpp>

#include <gtest/gtest.h>

#include <sstream>
#include <vector>

namespace {
using namespace cipher::security;

TEST(Secret, RedactsFormattingAndRequiresExplicitExposure) {
    const SecretString secret("super-secret");
    std::ostringstream output;
    output << secret;
    EXPECT_EQ(output.str(), "[REDACTED]");
    EXPECT_EQ(secret.redacted_display(), "[REDACTED]");
    EXPECT_EQ(secret.expose_secret(), "super-secret");
}

TEST(Artifact, MatchesRfc4231HmacAndRejectsTamperingOrWrongDomain) {
    std::vector<std::byte> key(20, std::byte{0x0b});
    const std::string_view message = "Hi There";
    const auto signature = hmac_sha256(key, std::span<const std::byte>{
        reinterpret_cast<const std::byte*>(message.data()), message.size()});
    EXPECT_EQ(signature.to_hex(),
              "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7");
    const auto payload = std::span<const std::byte>{
        reinterpret_cast<const std::byte*>(message.data()), message.size()};
    const auto artifact = sign_artifact("cipher-event/v1", key, payload);
    EXPECT_TRUE(verify_artifact("cipher-event/v1", key, payload, artifact));
    EXPECT_FALSE(verify_artifact("cipher-event/v2", key, payload, artifact));
    EXPECT_FALSE(verify_artifact("cipher-event/v1", key,
                                 std::span<const std::byte>{
                                     reinterpret_cast<const std::byte*>("Hi There!"), 10},
                                 artifact));
}
}  // namespace
