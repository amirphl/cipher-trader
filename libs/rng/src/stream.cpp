#include <cipher/core/canonical.hpp>
#include <cipher/core/digest.hpp>
#include <cipher/rng/philox.hpp>
#include <cipher/rng/stream.hpp>

namespace cipher::rng {

AddressableStream::AddressableStream(StreamKey key) noexcept {
    cipher::core::CanonicalWriter writer;
    writer.u64(key.root_seed);
    (void)writer.text(key.experiment);
    (void)writer.text(key.trial);
    (void)writer.text(key.label);
    const auto digest = cipher::core::sha256(writer.bytes());
    std::uint64_t halves[2]{};
    for (std::size_t word = 0; word < 2; ++word) {
        for (std::size_t index = 0; index < 8; ++index) {
            halves[word] |= static_cast<std::uint64_t>(
                                std::to_integer<unsigned int>(digest.bytes()[word * 8 + index]))
                            << (index * 8U);
        }
    }
    key_ = {static_cast<std::uint32_t>(halves[0]), static_cast<std::uint32_t>(halves[1])};
}

cipher::core::Result<std::uint64_t> AddressableStream::at(
    std::uint64_t logical_index) const noexcept {
    const auto output =
        Philox4x32_10::draw({static_cast<std::uint32_t>(logical_index),
                             static_cast<std::uint32_t>(logical_index >> 32U), 0, 0},
                            key_);
    return static_cast<std::uint64_t>(output[0]) | (static_cast<std::uint64_t>(output[1]) << 32U);
}

}  // namespace cipher::rng
