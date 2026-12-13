#include <cipher/core/canonical.hpp>

#include <bit>
#include <limits>

namespace cipher::core {

void CanonicalWriter::u8(std::uint8_t value) { output_.push_back(static_cast<std::byte>(value)); }
void CanonicalWriter::u16(std::uint16_t value) { little_endian(value, 2); }
void CanonicalWriter::u32(std::uint32_t value) { little_endian(value, 4); }
void CanonicalWriter::u64(std::uint64_t value) { little_endian(value, 8); }
void CanonicalWriter::i64(std::int64_t value) {
    little_endian(std::bit_cast<std::uint64_t>(value), 8);
}

void CanonicalWriter::bytes(std::span<const std::byte> value) {
    u32(static_cast<std::uint32_t>(value.size()));
    output_.insert(output_.end(), value.begin(), value.end());
}

Result<void> CanonicalWriter::text(std::string_view value) {
    if (value.size() > kMaxCanonicalPayload) {
        return cipher::core::unexpected(make_error(ErrorCode::CapacityExceeded, ErrorDomain::Core,
                                          "canonical text exceeds maximum payload"));
    }
    u32(static_cast<std::uint32_t>(value.size()));
    output_.insert(output_.end(), reinterpret_cast<const std::byte*>(value.data()),
                   reinterpret_cast<const std::byte*>(value.data() + value.size()));
    return {};
}

template <typename UInt>
void CanonicalWriter::little_endian(UInt value, std::size_t width) {
    for (std::size_t index = 0; index < width; ++index) {
        output_.push_back(static_cast<std::byte>((value >> (index * 8)) & 0xffU));
    }
}

Result<std::uint8_t> CanonicalReader::u8() {
    if (offset_ >= input_.size()) {
        return cipher::core::unexpected(make_error(ErrorCode::ParseFailed, ErrorDomain::Core,
                                          "truncated canonical input"));
    }
    return std::to_integer<std::uint8_t>(input_[offset_++]);
}

Result<bool> CanonicalReader::boolean() {
    const auto value = u8();
    if (!value) {
        return cipher::core::unexpected(value.error());
    }
    if (*value > 1) {
        return cipher::core::unexpected(make_error(ErrorCode::ParseFailed, ErrorDomain::Core,
                                          "canonical boolean must be zero or one"));
    }
    return *value == 1;
}

Result<std::uint16_t> CanonicalReader::u16() { return little_endian<std::uint16_t>(2); }
Result<std::uint32_t> CanonicalReader::u32() { return little_endian<std::uint32_t>(4); }
Result<std::uint64_t> CanonicalReader::u64() { return little_endian<std::uint64_t>(8); }
Result<std::int64_t> CanonicalReader::i64() {
    const auto value = u64();
    if (!value) {
        return cipher::core::unexpected(value.error());
    }
    return std::bit_cast<std::int64_t>(*value);
}

Result<std::span<const std::byte>> CanonicalReader::bytes(std::size_t max_length) {
    const auto length = u32();
    if (!length) {
        return cipher::core::unexpected(length.error());
    }
    if (*length > max_length || *length > kMaxCanonicalPayload ||
        input_.size() - offset_ < *length) {
        return cipher::core::unexpected(make_error(ErrorCode::ParseFailed, ErrorDomain::Core,
                                          "canonical byte length is invalid or truncated"));
    }
    const auto result = input_.subspan(offset_, *length);
    offset_ += *length;
    return result;
}

Result<std::string> CanonicalReader::text(std::size_t max_length) {
    const auto raw = bytes(max_length);
    if (!raw) {
        return cipher::core::unexpected(raw.error());
    }
    return std::string(reinterpret_cast<const char*>(raw->data()), raw->size());
}

template <typename UInt>
Result<UInt> CanonicalReader::little_endian(std::size_t width) {
    if (input_.size() - offset_ < width) {
        return cipher::core::unexpected(make_error(ErrorCode::ParseFailed, ErrorDomain::Core,
                                          "truncated canonical integer"));
    }
    UInt value = 0;
    for (std::size_t index = 0; index < width; ++index) {
        value |= static_cast<UInt>(static_cast<UInt>(std::to_integer<unsigned int>(input_[offset_++]))
                 << (index * 8U));
    }
    return value;
}

}  // namespace cipher::core
