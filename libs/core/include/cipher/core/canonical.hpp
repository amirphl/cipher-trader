#pragma once

#include <cipher/core/error.hpp>
#include <cstddef>
#include <cstdint>
#include <span>
#include <string>
#include <string_view>
#include <vector>

namespace cipher::core {

inline constexpr std::size_t kMaxCanonicalPayload = 16U * 1024U * 1024U;

class CanonicalWriter {
   public:
    void u8(std::uint8_t value);
    void boolean(bool value) { u8(value ? 1 : 0); }
    void u16(std::uint16_t value);
    void u32(std::uint32_t value);
    void u64(std::uint64_t value);
    void i64(std::int64_t value);
    void bytes(std::span<const std::byte> value);
    Result<void> text(std::string_view value);
    [[nodiscard]] std::span<const std::byte> bytes() const noexcept { return output_; }

   private:
    template <typename UInt>
    void little_endian(UInt value, std::size_t width);
    std::vector<std::byte> output_;
};

class CanonicalReader {
   public:
    explicit CanonicalReader(std::span<const std::byte> input) : input_(input) {}
    Result<std::uint8_t> u8();
    Result<bool> boolean();
    Result<std::uint16_t> u16();
    Result<std::uint32_t> u32();
    Result<std::uint64_t> u64();
    Result<std::int64_t> i64();
    Result<std::span<const std::byte>> bytes(std::size_t max_length);
    Result<std::string> text(std::size_t max_length);
    [[nodiscard]] bool finish() const noexcept { return offset_ == input_.size(); }

   private:
    template <typename UInt>
    Result<UInt> little_endian(std::size_t width);
    std::span<const std::byte> input_;
    std::size_t offset_ = 0;
};

}  // namespace cipher::core
