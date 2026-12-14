#pragma once

#include <array>
#include <cipher/core/error.hpp>
#include <cstdint>
#include <string_view>

namespace cipher::rng {

struct StreamKey {
    std::uint64_t root_seed;
    std::string_view experiment;
    std::string_view trial;
    std::string_view label;
};

class AddressableStream {
   public:
    explicit AddressableStream(StreamKey key) noexcept;
    [[nodiscard]] cipher::core::Result<std::uint64_t> at(
        std::uint64_t logical_index) const noexcept;
    [[nodiscard]] cipher::core::Result<std::uint64_t> cursor(
        std::uint64_t logical_index) const noexcept {
        return at(logical_index);
    }

   private:
    std::array<std::uint32_t, 2> key_{};
};

}  // namespace cipher::rng
