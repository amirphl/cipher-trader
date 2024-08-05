#pragma once

#include <string_view>

namespace cipher::core {

struct BuildInfo {
    std::string_view product;
    std::string_view version;
    std::string_view compiler;
    long long cxx_standard;
    bool debug;
};

[[nodiscard]] BuildInfo build_info() noexcept;

}  // namespace cipher::core
