#include <gtest/gtest.h>

#include <cipher/core/build_info.hpp>

namespace {

TEST(BuildInfo, ReportsCipherTraderAndVersion) {
    const auto info = cipher::core::build_info();
    EXPECT_EQ(info.product, "Cipher Trader");
    EXPECT_EQ(info.version, "0.1.0-dev");
}

TEST(BuildInfo, ReportsCompilerAndActualBuildMode) {
    const auto info = cipher::core::build_info();
    EXPECT_FALSE(info.compiler.empty());
    EXPECT_EQ(info.cxx_standard, __cplusplus);
#ifdef NDEBUG
    EXPECT_FALSE(info.debug);
#else
    EXPECT_TRUE(info.debug);
#endif
}

}  // namespace
