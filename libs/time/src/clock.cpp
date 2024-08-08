#include <cipher/time/clock.hpp>

#include <chrono>

namespace cipher::time {

bool compatible(MonotonicReading left, MonotonicReading right) noexcept {
    return left.host_id == right.host_id && left.boot_id == right.boot_id;
}

cipher::core::Result<std::int64_t> elapsed(MonotonicReading start,
                                           MonotonicReading end) noexcept {
    if (!compatible(start, end)) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::ClockMismatch, cipher::core::ErrorDomain::Time,
            "monotonic readings belong to different host or boot identities"));
    }
    if (end.nanoseconds < start.nanoseconds) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Time,
            "monotonic reading regressed within the same boot"));
    }
    return end.nanoseconds - start.nanoseconds;
}

WallClockReading RealClock::wall_now() const noexcept {
    const auto count = std::chrono::duration_cast<std::chrono::nanoseconds>(
                           std::chrono::system_clock::now().time_since_epoch())
                           .count();
    return {count};
}

MonotonicReading RealClock::monotonic_now() const noexcept {
    const auto count = std::chrono::duration_cast<std::chrono::nanoseconds>(
                           std::chrono::steady_clock::now().time_since_epoch())
                           .count();
    return {count, host_id_, boot_id_};
}

cipher::core::Result<void> SimulatedClock::advance_to(std::int64_t next_ns) noexcept {
    auto current = now_.load(std::memory_order_acquire);
    while (next_ns >= current) {
        if (now_.compare_exchange_weak(current, next_ns, std::memory_order_acq_rel)) {
            return {};
        }
    }
    return cipher::core::unexpected(cipher::core::make_error(
        cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Time,
        "simulated clock cannot move backwards"));
}

}  // namespace cipher::time
