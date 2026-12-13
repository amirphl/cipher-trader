#include <cipher/core/id.hpp>

#include <cstddef>
#include <cstdint>

extern "C" int LLVMFuzzerTestOneInput(const std::uint8_t* data, std::size_t size) {
    (void)cipher::core::OrderId::parse(
        std::string_view{reinterpret_cast<const char*>(data), size});
    return 0;
}
