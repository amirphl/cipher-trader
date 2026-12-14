#pragma once

#include <atomic>
#include <cipher/core/error.hpp>
#include <cstdint>

namespace cipher::time {

struct WallClockReading {
    std::int64_t unix_ns;
};
struct MonotonicReading {
    std::int64_t nanoseconds;
    std::uint64_t host_id;
    std::uint64_t boot_id;
};

[[nodiscard]] bool compatible(MonotonicReading left, MonotonicReading right) noexcept;
[[nodiscard]] cipher::core::Result<std::int64_t> elapsed(MonotonicReading start,
                                                         MonotonicReading end) noexcept;

class RealClock {
   public:
    RealClock(std::uint64_t host_id, std::uint64_t boot_id) noexcept
        : host_id_(host_id), boot_id_(boot_id) {}
    [[nodiscard]] WallClockReading wall_now() const noexcept;
    [[nodiscard]] MonotonicReading monotonic_now() const noexcept;

   private:
    std::uint64_t host_id_;
    std::uint64_t boot_id_;
};

class SimulatedClock {
   public:
    explicit SimulatedClock(std::int64_t initial_ns = 0) : now_(initial_ns) {}
    [[nodiscard]] std::int64_t now_ns() const noexcept {
        return now_.load(std::memory_order_acquire);
    }
    [[nodiscard]] cipher::core::Result<void> advance_to(std::int64_t next_ns) noexcept;

   private:
    std::atomic<std::int64_t> now_;
};

}  // namespace cipher::time
