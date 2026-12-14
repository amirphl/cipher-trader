#pragma once

#include <array>
#include <cstddef>
#include <span>
#include <string>
#include <string_view>

namespace cipher::core {

class Digest256 {
   public:
    explicit Digest256(std::array<std::byte, 32> bytes) : bytes_(bytes) {}
    [[nodiscard]] std::span<const std::byte> bytes() const noexcept { return bytes_; }
    [[nodiscard]] std::string to_hex() const;
    friend bool operator==(const Digest256&, const Digest256&) = default;

   private:
    std::array<std::byte, 32> bytes_;
};

[[nodiscard]] Digest256 sha256(std::span<const std::byte> input) noexcept;

}  // namespace cipher::core
