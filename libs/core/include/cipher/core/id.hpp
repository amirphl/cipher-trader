#pragma once

#include <array>
#include <cipher/core/error.hpp>
#include <compare>
#include <cstddef>
#include <optional>
#include <span>
#include <string>
#include <string_view>

namespace cipher::core {

template <typename Tag>
class StrongId {
   public:
    static Result<StrongId> parse(std::string_view text) noexcept {
        if (text.size() != 36) {
            return cipher::core::unexpected(
                make_error(ErrorCode::ParseFailed, ErrorDomain::Core,
                           "strong ID must contain 36 canonical characters"));
        }
        StrongId id;
        std::size_t output = 0;
        for (std::size_t index = 0; index < text.size();) {
            if (index == 8 || index == 13 || index == 18 || index == 23) {
                if (text[index] != '-') {
                    return cipher::core::unexpected(make_error(ErrorCode::ParseFailed,
                                                               ErrorDomain::Core,
                                                               "strong ID hyphen is misplaced"));
                }
                index += 1;
                continue;
            }
            const auto high = nibble(text[index]);
            const auto low = nibble(text[index + 1]);
            if (!high || !low) {
                return cipher::core::unexpected(
                    make_error(ErrorCode::ParseFailed, ErrorDomain::Core,
                               "strong ID requires lowercase hexadecimal"));
            }
            id.bytes_[output++] = static_cast<std::byte>((*high << 4U) | *low);
            index += 2;
        }
        return id;
    }

    [[nodiscard]] std::string to_string() const {
        constexpr char digits[] = "0123456789abcdef";
        std::string result;
        result.reserve(36);
        for (std::size_t index = 0; index < bytes_.size(); ++index) {
            if (index == 4 || index == 6 || index == 8 || index == 10) {
                result.push_back('-');
            }
            const auto value = std::to_integer<unsigned int>(bytes_[index]);
            result.push_back(digits[value >> 4U]);
            result.push_back(digits[value & 15U]);
        }
        return result;
    }

    [[nodiscard]] std::span<const std::byte> bytes() const noexcept { return bytes_; }
    [[nodiscard]] bool is_nil() const noexcept { return bytes_ == std::array<std::byte, 16>{}; }
    friend bool operator==(const StrongId&, const StrongId&) = default;

   private:
    std::array<std::byte, 16> bytes_{};

    static std::optional<unsigned int> nibble(char value) noexcept {
        if (value >= '0' && value <= '9') {
            return static_cast<unsigned int>(value - '0');
        }
        if (value >= 'a' && value <= 'f') {
            return static_cast<unsigned int>(value - 'a' + 10);
        }
        return std::nullopt;
    }
};

struct SessionTag;
struct StrategyTag;
struct PluginTag;
struct VenueTag;
struct AccountTag;
struct InstrumentTag;
struct OrderTag;
struct FillTag;
struct TradeTag;
struct JobTag;
struct DatasetTag;
struct TransactionTag;
struct RequestTag;
struct CorrelationTag;

using SessionId = StrongId<SessionTag>;
using StrategyId = StrongId<StrategyTag>;
using PluginId = StrongId<PluginTag>;
using VenueId = StrongId<VenueTag>;
using AccountId = StrongId<AccountTag>;
using InstrumentId = StrongId<InstrumentTag>;
using OrderId = StrongId<OrderTag>;
using FillId = StrongId<FillTag>;
using TradeId = StrongId<TradeTag>;
using JobId = StrongId<JobTag>;
using DatasetId = StrongId<DatasetTag>;
using TransactionId = StrongId<TransactionTag>;
using RequestId = StrongId<RequestTag>;
using CorrelationId = StrongId<CorrelationTag>;

}  // namespace cipher::core
