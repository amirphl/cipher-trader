#include <cipher/numeric/decimal.hpp>

#include <cstddef>
#include <cstdint>

extern "C" int LLVMFuzzerTestOneInput(const std::uint8_t* data, std::size_t size) {
    const auto parsed = cipher::numeric::Decimal::parse(
        std::string_view{reinterpret_cast<const char*>(data), size});
    if (parsed) {
        (void)parsed->rescale(6, cipher::numeric::RoundingMode::HalfEven);
    }
    return 0;
}
