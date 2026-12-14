#pragma once

#include <algorithm>
#include <array>
#include <cipher/core/error.hpp>
#include <cstddef>
#include <optional>
#include <span>
#include <type_traits>
#include <utility>

namespace cipher::core {

template <typename T, std::size_t Capacity>
class BoundedQueue {
   public:
    Result<void> push(const T& value) { return emplace(value); }
    Result<void> push(T&& value) { return emplace(std::move(value)); }

    std::optional<T> try_pop() {
        if (count_ == 0) {
            return std::nullopt;
        }
        T result = std::move(*slots_[head_]);
        slots_[head_].reset();
        head_ = (head_ + 1) % Capacity;
        --count_;
        return result;
    }

    [[nodiscard]] std::size_t size() const noexcept { return count_; }
    [[nodiscard]] bool empty() const noexcept { return count_ == 0; }
    [[nodiscard]] bool full() const noexcept { return count_ == Capacity; }

   private:
    template <typename U>
    Result<void> emplace(U&& value) {
        if (full()) {
            return cipher::core::unexpected(make_error(ErrorCode::CapacityExceeded,
                                                       ErrorDomain::Core, "bounded queue is full"));
        }
        slots_[(head_ + count_) % Capacity].emplace(std::forward<U>(value));
        ++count_;
        return {};
    }

    std::array<std::optional<T>, Capacity> slots_{};
    std::size_t head_ = 0;
    std::size_t count_ = 0;
};

template <std::size_t Capacity>
class BoundedBuffer {
   public:
    Result<void> assign(std::span<const std::byte> input) {
        if (input.size() > Capacity) {
            return cipher::core::unexpected(make_error(ErrorCode::CapacityExceeded,
                                                       ErrorDomain::Core,
                                                       "input exceeds bounded buffer capacity"));
        }
        std::copy_n(input.data(), input.size(), bytes_.data());
        size_ = input.size();
        return {};
    }

    [[nodiscard]] std::span<const std::byte> bytes() const noexcept {
        return {bytes_.data(), size_};
    }
    [[nodiscard]] std::size_t size() const noexcept { return size_; }

   private:
    std::array<std::byte, Capacity> bytes_{};
    std::size_t size_ = 0;
};

}  // namespace cipher::core
