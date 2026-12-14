#include <algorithm>
#include <array>
#include <cipher/security/artifact.hpp>
#include <cstdint>
#include <vector>

namespace cipher::security {

cipher::core::Digest256 hmac_sha256(std::span<const std::byte> key,
                                    std::span<const std::byte> message) noexcept {
    std::array<std::byte, 64> normalized{};
    if (key.size() > normalized.size()) {
        const auto digest = cipher::core::sha256(key);
        std::copy_n(digest.bytes().data(), digest.bytes().size(), normalized.data());
    } else {
        std::copy_n(key.data(), key.size(), normalized.data());
    }
    std::array<std::byte, 64> inner_pad{};
    std::array<std::byte, 64> outer_pad{};
    for (std::size_t index = 0; index < 64; ++index) {
        const auto value = std::to_integer<unsigned int>(normalized[index]);
        inner_pad[index] = static_cast<std::byte>(value ^ 0x36U);
        outer_pad[index] = static_cast<std::byte>(value ^ 0x5cU);
    }
    std::vector<std::byte> inner;
    inner.reserve(64 + message.size());
    inner.insert(inner.end(), inner_pad.begin(), inner_pad.end());
    inner.insert(inner.end(), message.begin(), message.end());
    const auto inner_digest = cipher::core::sha256(inner);
    std::vector<std::byte> outer;
    outer.reserve(64 + 32);
    outer.insert(outer.end(), outer_pad.begin(), outer_pad.end());
    outer.insert(outer.end(), inner_digest.bytes().begin(), inner_digest.bytes().end());
    return cipher::core::sha256(outer);
}

cipher::core::Digest256 sign_artifact(std::string_view domain, std::span<const std::byte> key,
                                      std::span<const std::byte> payload) {
    std::vector<std::byte> separated;
    separated.reserve(4 + domain.size() + payload.size());
    const auto length = static_cast<std::uint32_t>(domain.size());
    const std::array<std::byte, 4> length_bytes{static_cast<std::byte>(length & 0xffU),
                                                static_cast<std::byte>((length >> 8U) & 0xffU),
                                                static_cast<std::byte>((length >> 16U) & 0xffU),
                                                static_cast<std::byte>((length >> 24U) & 0xffU)};
    separated.insert(separated.end(), length_bytes.begin(), length_bytes.end());
    separated.insert(separated.end(), reinterpret_cast<const std::byte*>(domain.data()),
                     reinterpret_cast<const std::byte*>(domain.data() + domain.size()));
    separated.insert(separated.end(), payload.begin(), payload.end());
    return hmac_sha256(key, separated);
}

bool verify_artifact(std::string_view domain, std::span<const std::byte> key,
                     std::span<const std::byte> payload, const cipher::core::Digest256& signature) {
    const auto expected = sign_artifact(domain, key, payload);
    unsigned int difference = 0;
    for (std::size_t index = 0; index < 32; ++index) {
        difference |= std::to_integer<unsigned int>(expected.bytes()[index]) ^
                      std::to_integer<unsigned int>(signature.bytes()[index]);
    }
    return difference == 0;
}

}  // namespace cipher::security
