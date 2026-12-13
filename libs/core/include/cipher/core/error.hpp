#pragma once

#include <algorithm>
#include <array>
#include <cstddef>
#include <expected>
#include <string_view>

namespace cipher::core {

inline constexpr std::size_t kMaxErrorText = 128;

enum class ErrorCode {
    InvalidArgument,
    ParseFailed,
    Overflow,
    Underflow,
    DivisionByZero,
    InvalidScale,
    OutOfRange,
    Cancelled,
    CapacityExceeded,
    NotFound,
    DuplicateId,
    IncompatibleSchema,
    UnknownMandatoryField,
    IntegrityMismatch,
    AuthenticationFailed,
    ClockMismatch,
    StaleSample,
    Unsupported,
    Internal,
};

enum class ErrorDomain { Core, Time, Numeric, Rng, Security, Event, Config };

class Error {
public:
    Error(ErrorCode code, ErrorDomain domain, std::string_view message,
          bool retryable = false, std::string_view context = {}) noexcept
        : code_(code), domain_(domain), retryable_(retryable) {
        message_size_ = copy_bounded(message, message_storage_);
        context_size_ = copy_bounded(context, context_storage_);
    }

    [[nodiscard]] ErrorCode code() const noexcept { return code_; }
    [[nodiscard]] ErrorDomain domain() const noexcept { return domain_; }
    [[nodiscard]] std::string_view message() const noexcept {
        return {message_storage_.data(), message_size_};
    }
    [[nodiscard]] bool retryable() const noexcept { return retryable_; }
    [[nodiscard]] std::string_view context() const noexcept {
        return {context_storage_.data(), context_size_};
    }

private:
    std::array<char, kMaxErrorText> message_storage_{};
    std::array<char, kMaxErrorText> context_storage_{};
    std::size_t message_size_ = 0;
    std::size_t context_size_ = 0;
    ErrorCode code_;
    ErrorDomain domain_;
    bool retryable_;

    static std::size_t copy_bounded(std::string_view input, std::array<char, kMaxErrorText>& output) noexcept {
        const auto count = std::min(input.size(), output.size());
        std::copy_n(input.data(), count, output.data());
        return count;
    }
};

template <typename T>
using Result = std::expected<T, Error>;

inline Error make_error(ErrorCode code, ErrorDomain domain, std::string_view message,
                        bool retryable = false, std::string_view context = {}) noexcept {
    return Error{code, domain, message, retryable, context};
}

}  // namespace cipher::core
