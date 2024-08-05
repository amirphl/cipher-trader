#include <cipher/core/build_info.hpp>

namespace cipher::core {

BuildInfo build_info() noexcept {
    return BuildInfo{
        .product = "Cipher Trader",
        .version = CIPHER_VERSION,
        .compiler = CIPHER_COMPILER,
        .cxx_standard = __cplusplus,
#ifdef NDEBUG
        .debug = false,
#else
        .debug = true,
#endif
    };
}

}  // namespace cipher::core
