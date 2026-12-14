#pragma once

#include <algorithm>
#include <array>
#include <cstddef>
#include <string_view>
#include <type_traits>
#include <utility>
#include <variant>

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
    Error(ErrorCode code, ErrorDomain domain, std::string_view message, bool retryable = false,
          std::string_view context = {}) noexcept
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

    static std::size_t copy_bounded(std::string_view input,
                                    std::array<char, kMaxErrorText>& output) noexcept {
        const auto count = std::min(input.size(), output.size());
        std::copy_n(input.data(), count, output.data());
        return count;
    }
};

struct Unexpected {
    Error error;
};

[[nodiscard]] inline Unexpected unexpected(Error error) noexcept {
    return Unexpected{std::move(error)};
}

template <typename T>
class Result {
   public:
    template <typename U = T>
        requires std::is_constructible_v<T, U&&>
    Result(U&& value) : storage_(std::forward<U>(value)) {}
    Result(Unexpected unexpected) : storage_(std::move(unexpected.error)) {}

    [[nodiscard]] bool has_value() const noexcept { return std::holds_alternative<T>(storage_); }
    [[nodiscard]] explicit operator bool() const noexcept { return has_value(); }
    [[nodiscard]] T& value() & { return std::get<T>(storage_); }
    [[nodiscard]] const T& value() const& { return std::get<T>(storage_); }
    [[nodiscard]] Error& error() & { return std::get<Error>(storage_); }
    [[nodiscard]] const Error& error() const& { return std::get<Error>(storage_); }
    [[nodiscard]] T& operator*() & { return value(); }
    [[nodiscard]] const T& operator*() const& { return value(); }
    [[nodiscard]] T* operator->() { return &value(); }
    [[nodiscard]] const T* operator->() const { return &value(); }

    template <typename F>
    [[nodiscard]] auto transform(F&& function) {
        using Output = std::invoke_result_t<F, T&>;
        if (!has_value()) return Result<Output>{unexpected(error())};
        return Result<Output>{std::forward<F>(function)(value())};
    }

    friend bool operator==(const Result& result, const T& expected) {
        return result.has_value() && result.value() == expected;
    }

   private:
    std::variant<T, Error> storage_;
};

template <>
class Result<void> {
   public:
    Result() = default;
    Result(Unexpected unexpected) : error_(std::move(unexpected.error)), failed_(true) {}
    [[nodiscard]] bool has_value() const noexcept { return !failed_; }
    [[nodiscard]] explicit operator bool() const noexcept { return has_value(); }
    [[nodiscard]] const Error& error() const { return error_; }
    void value() const noexcept {}

   private:
    Error error_{ErrorCode::Internal, ErrorDomain::Core, "unused error"};
    bool failed_ = false;
};

inline Error make_error(ErrorCode code, ErrorDomain domain, std::string_view message,
                        bool retryable = false, std::string_view context = {}) noexcept {
    return Error{code, domain, message, retryable, context};
}

}  // namespace cipher::core
