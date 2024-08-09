#include <gtest/gtest.h>

#include <array>
#include <cipher/core/canonical.hpp>
#include <cipher/core/config.hpp>
#include <cipher/core/digest.hpp>
#include <cstddef>
#include <string>
#include <vector>

namespace {
using cipher::core::ConfigSet;
using cipher::core::ConfigSource;
using cipher::core::ConfigValue;

std::string hex(std::span<const std::byte> bytes) {
    constexpr char digits[] = "0123456789abcdef";
    std::string output;
    for (const auto value : bytes) {
        const auto number = std::to_integer<unsigned int>(value);
        output.push_back(digits[number >> 4]);
        output.push_back(digits[number & 15U]);
    }
    return output;
}

TEST(Canonical, EncodesIntegersLittleEndianAndRejectsTruncation) {
    cipher::core::CanonicalWriter writer;
    writer.u64(0x0102030405060708ULL);
    writer.text("ab");
    const auto bytes = writer.bytes();
    EXPECT_EQ(hex(bytes), "0807060504030201020000006162");

    cipher::core::CanonicalReader reader(bytes);
    EXPECT_EQ(reader.u64().value(), 0x0102030405060708ULL);
    EXPECT_EQ(reader.text(4).value(), "ab");
    EXPECT_TRUE(reader.finish());
    EXPECT_FALSE(cipher::core::CanonicalReader(bytes.first(3)).u64().has_value());
    EXPECT_FALSE(cipher::core::CanonicalReader(bytes).finish());
}

TEST(Digest, MatchesStandardSha256AbcVector) {
    constexpr std::string_view input = "abc";
    const auto digest = cipher::core::sha256(
        std::span<const std::byte>{reinterpret_cast<const std::byte*>(input.data()), input.size()});
    EXPECT_EQ(digest.to_hex(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

TEST(Config, SortsFieldsAndHashesCanonicalRedactedRepresentation) {
    const auto first = ConfigSet::create({
        {"mode", ConfigValue{std::string("deterministic")}, ConfigSource::Cli, false},
        {"api_key", ConfigValue{std::string("super-secret")}, ConfigSource::SecretReference, true},
    });
    const auto second = ConfigSet::create({
        {"api_key", ConfigValue{std::string("super-secret")}, ConfigSource::SecretReference, true},
        {"mode", ConfigValue{std::string("deterministic")}, ConfigSource::Cli, false},
    });
    ASSERT_TRUE(first.has_value());
    ASSERT_TRUE(second.has_value());
    EXPECT_EQ(first->canonical_bytes(), second->canonical_bytes());
    EXPECT_EQ(first->digest(), second->digest());
    EXPECT_EQ(first->redacted_display().find("super-secret"), std::string::npos);
    EXPECT_NE(first->redacted_display().find("[REDACTED]"), std::string::npos);
    EXPECT_FALSE(ConfigSet::create({
                                       {"same", ConfigValue{1}, ConfigSource::Default, false},
                                       {"same", ConfigValue{2}, ConfigSource::Cli, false},
                                   })
                     .has_value());
}
}  // namespace
