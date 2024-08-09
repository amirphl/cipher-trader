#include <cipher/rng/philox.hpp>

namespace cipher::rng {

std::array<std::uint32_t, 4> Philox4x32_10::draw(std::array<std::uint32_t, 4> counter,
                                                 std::array<std::uint32_t, 2> key) noexcept {
    for (int round = 0; round < 10; ++round) {
        const auto product0 = static_cast<std::uint64_t>(0xd2511f53U) * counter[0];
        const auto product1 = static_cast<std::uint64_t>(0xcd9e8d57U) * counter[2];
        const auto hi0 = static_cast<std::uint32_t>(product0 >> 32U);
        const auto lo0 = static_cast<std::uint32_t>(product0);
        const auto hi1 = static_cast<std::uint32_t>(product1 >> 32U);
        const auto lo1 = static_cast<std::uint32_t>(product1);
        counter = {(hi1 ^ counter[1] ^ key[0]), lo1, (hi0 ^ counter[3] ^ key[1]), lo0};
        key = {key[0] + 0x9e3779b9U, key[1] + 0xbb67ae85U};
    }
    return counter;
}

}  // namespace cipher::rng
