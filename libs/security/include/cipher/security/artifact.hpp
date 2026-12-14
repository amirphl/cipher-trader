#pragma once

#include <cipher/core/digest.hpp>
#include <cstddef>
#include <span>
#include <string_view>

namespace cipher::security {

[[nodiscard]] cipher::core::Digest256 hmac_sha256(std::span<const std::byte> key,
                                                  std::span<const std::byte> message) noexcept;
[[nodiscard]] cipher::core::Digest256 sign_artifact(std::string_view domain,
                                                    std::span<const std::byte> key,
                                                    std::span<const std::byte> payload);
[[nodiscard]] bool verify_artifact(std::string_view domain, std::span<const std::byte> key,
                                   std::span<const std::byte> payload,
                                   const cipher::core::Digest256& signature);

}  // namespace cipher::security
