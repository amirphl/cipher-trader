#include <cipher/core/build_info.hpp>
#include <cipher/observability/logger.hpp>

#include <string>
#include <string_view>

int main() {
    const auto build = cipher::core::build_info();
    if (build.product != "Cipher Trader" || build.cxx_standard < 202302L) {
        return 1;
    }
    std::string output;
    cipher::observability::Logger logger{
        [&output](std::string_view record) { output = record; },
    };
    logger.log(cipher::observability::Level::info, "consumer_started");
    return output.find("consumer_started") == std::string::npos ? 1 : 0;
}
