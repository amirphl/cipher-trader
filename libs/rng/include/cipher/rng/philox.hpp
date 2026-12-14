#pragma once

#include <array>
#include <cstdint>

namespace cipher::rng {

class Philox4x32_10 {
   public:
    static std::array<std::uint32_t, 4> draw(std::array<std::uint32_t, 4> counter,
                                             std::array<std::uint32_t, 2> key) noexcept;
};

}  // namespace cipher::rng
