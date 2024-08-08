#include <cipher/core/canonical.hpp>
#include <cipher/time/timestamp.hpp>

#include <cstddef>
#include <cstdint>

extern "C" int LLVMFuzzerTestOneInput(const std::uint8_t* data, std::size_t size) {
    cipher::core::CanonicalReader reader{
        {reinterpret_cast<const std::byte*>(data), size}};
    const auto ticks = reader.i64();
    if (ticks) {
        (void)cipher::time::rescale(*ticks, cipher::time::TimeUnit::Nanoseconds,
                                    cipher::time::TimeUnit::Seconds);
    }
    return 0;
}
