#include <algorithm>
#include <bit>
#include <cipher/core/digest.hpp>
#include <cstdint>

namespace cipher::core {
namespace {
constexpr std::array<std::uint32_t, 64> kRound = {
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2};

std::uint32_t read_be(std::span<const std::byte> block, std::size_t offset) noexcept {
    return (static_cast<std::uint32_t>(std::to_integer<unsigned int>(block[offset])) << 24U) |
           (static_cast<std::uint32_t>(std::to_integer<unsigned int>(block[offset + 1])) << 16U) |
           (static_cast<std::uint32_t>(std::to_integer<unsigned int>(block[offset + 2])) << 8U) |
           static_cast<std::uint32_t>(std::to_integer<unsigned int>(block[offset + 3]));
}

void compress(std::array<std::uint32_t, 8>& state, std::span<const std::byte> block) noexcept {
    std::array<std::uint32_t, 64> words{};
    for (std::size_t index = 0; index < 16; ++index) {
        words[index] = read_be(block, index * 4);
    }
    for (std::size_t index = 16; index < 64; ++index) {
        const auto s0 = std::rotr(words[index - 15], 7) ^ std::rotr(words[index - 15], 18) ^
                        (words[index - 15] >> 3U);
        const auto s1 = std::rotr(words[index - 2], 17) ^ std::rotr(words[index - 2], 19) ^
                        (words[index - 2] >> 10U);
        words[index] = words[index - 16] + s0 + words[index - 7] + s1;
    }
    auto a = state[0];
    auto b = state[1];
    auto c = state[2];
    auto d = state[3];
    auto e = state[4];
    auto f = state[5];
    auto g = state[6];
    auto h = state[7];
    for (std::size_t index = 0; index < 64; ++index) {
        const auto s1 = std::rotr(e, 6) ^ std::rotr(e, 11) ^ std::rotr(e, 25);
        const auto choice = (e & f) ^ (~e & g);
        const auto temp1 = h + s1 + choice + kRound[index] + words[index];
        const auto s0 = std::rotr(a, 2) ^ std::rotr(a, 13) ^ std::rotr(a, 22);
        const auto majority = (a & b) ^ (a & c) ^ (b & c);
        const auto temp2 = s0 + majority;
        h = g;
        g = f;
        f = e;
        e = d + temp1;
        d = c;
        c = b;
        b = a;
        a = temp1 + temp2;
    }
    state[0] += a;
    state[1] += b;
    state[2] += c;
    state[3] += d;
    state[4] += e;
    state[5] += f;
    state[6] += g;
    state[7] += h;
}
}  // namespace

Digest256 sha256(std::span<const std::byte> input) noexcept {
    const auto total_bits = static_cast<std::uint64_t>(input.size()) * 8U;
    std::array<std::uint32_t, 8> state = {0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
                                          0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19};
    while (input.size() >= 64) {
        compress(state, input.first(64));
        input = input.subspan(64);
    }
    std::array<std::byte, 128> tail{};
    std::copy_n(input.data(), input.size(), tail.data());
    tail[input.size()] = std::byte{0x80};
    const std::size_t padded_size = input.size() < 56 ? 64 : 128;
    for (std::size_t index = 0; index < 8; ++index) {
        tail[padded_size - 1U - index] =
            static_cast<std::byte>((total_bits >> (index * 8U)) & 0xffU);
    }
    compress(state, std::span{tail}.first(64));
    if (padded_size == 128) {
        compress(state, std::span{tail}.subspan(64, 64));
    }
    std::array<std::byte, 32> output{};
    for (std::size_t word = 0; word < 8; ++word) {
        for (std::size_t byte = 0; byte < 4; ++byte) {
            output[word * 4 + byte] =
                static_cast<std::byte>((state[word] >> (24U - byte * 8U)) & 0xffU);
        }
    }
    return Digest256{output};
}

std::string Digest256::to_hex() const {
    constexpr char digits[] = "0123456789abcdef";
    std::string output;
    output.reserve(64);
    for (const auto byte : bytes_) {
        const auto value = std::to_integer<unsigned int>(byte);
        output.push_back(digits[value >> 4U]);
        output.push_back(digits[value & 15U]);
    }
    return output;
}

}  // namespace cipher::core
