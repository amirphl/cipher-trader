cmake_minimum_required(VERSION 3.25)

project(cipher_trader VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

include(GNUInstallDirs)
list(APPEND CMAKE_MODULE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/cmake")
option(CIPHER_BENCHMARKS "Build benchmark targets" OFF)
option(CIPHER_FUZZING "Build Clang/libFuzzer targets" OFF)
option(CIPHER_LTO "Enable interprocedural optimization" OFF)
include(ProjectOptions)
include(CompilerWarnings)
include(Fuzzing)

find_package(CLI11 CONFIG QUIET)
if(NOT CLI11_FOUND)
    include(FetchContent)
    FetchContent_Declare(cli11
        GIT_REPOSITORY https://github.com/CLIUtils/CLI11.git
        GIT_TAG 37bb6edc5317e99af72ef48405e65d9ca5218861
        GIT_SHALLOW TRUE)
    FetchContent_MakeAvailable(cli11)
endif()
find_package(fmt CONFIG REQUIRED)
find_package(spdlog CONFIG REQUIRED)
find_package(GTest CONFIG REQUIRED)
if(fmt_LIBRARIES)
    set(CIPHER_FMT_LIBRARIES ${fmt_LIBRARIES})
else()
    set(CIPHER_FMT_LIBRARIES fmt::fmt)
endif()
if(spdlog_LIBRARIES)
    set(CIPHER_SPDLOG_LIBRARIES ${spdlog_LIBRARIES})
else()
    set(CIPHER_SPDLOG_LIBRARIES spdlog::spdlog)
endif()
foreach(dependency_target fmt::fmt spdlog::spdlog gtest::gtest_main gtest::gtest)
    if(TARGET ${dependency_target})
        get_target_property(dependency_location ${dependency_target} IMPORTED_LOCATION)
        get_target_property(dependency_links ${dependency_target} INTERFACE_LINK_LIBRARIES)
        message(STATUS "Conan target ${dependency_target}: location=${dependency_location}; links=${dependency_links}")
    endif()
endforeach()
message(STATUS "fmt variables: libraries=${fmt_LIBRARIES}; libdirs=${fmt_LIB_DIRS}")
message(STATUS "spdlog variables: libraries=${spdlog_LIBRARIES}; libdirs=${spdlog_LIB_DIRS}")
message(STATUS "GTest variables: libraries=${GTest_LIBRARIES}; libdirs=${GTest_LIB_DIRS}")

enable_testing()

add_subdirectory(libs/core)
add_subdirectory(libs/time)
add_subdirectory(libs/numeric)
add_subdirectory(libs/rng)
add_subdirectory(libs/simd)
add_subdirectory(libs/security)
add_subdirectory(libs/event)
add_subdirectory(libs/observability)
add_subdirectory(apps/cipher)

add_subdirectory(tests/unit)
if(CIPHER_BENCHMARKS)
    find_package(benchmark CONFIG REQUIRED)
    add_subdirectory(tests/benchmarks)
endif()
if(CIPHER_FUZZING)
    add_subdirectory(tests/fuzz)
endif()

include(CMakePackageConfigHelpers)

install(TARGETS cipher_core cipher_time cipher_numeric cipher_rng cipher_simd
    cipher_security cipher_event cipher_observability cipher_cli
    EXPORT CipherTraderTargets
    ARCHIVE DESTINATION "${CMAKE_INSTALL_LIBDIR}"
    RUNTIME DESTINATION "${CMAKE_INSTALL_BINDIR}"
    INCLUDES DESTINATION "${CMAKE_INSTALL_INCLUDEDIR}")
install(DIRECTORY libs/core/include/ libs/time/include/ libs/numeric/include/
    libs/rng/include/ libs/simd/include/ libs/security/include/ libs/event/include/
    libs/observability/include/
    DESTINATION "${CMAKE_INSTALL_INCLUDEDIR}")
install(EXPORT CipherTraderTargets
    NAMESPACE cipher::
    DESTINATION "${CMAKE_INSTALL_LIBDIR}/cmake/CipherTrader")

configure_package_config_file(
    cmake/CipherTraderConfig.cmake.in
    "${CMAKE_CURRENT_BINARY_DIR}/CipherTraderConfig.cmake"
    INSTALL_DESTINATION "${CMAKE_INSTALL_LIBDIR}/cmake/CipherTrader")
write_basic_package_version_file(
    "${CMAKE_CURRENT_BINARY_DIR}/CipherTraderConfigVersion.cmake"
    VERSION "${PROJECT_VERSION}"
    COMPATIBILITY SameMajorVersion)
install(FILES
    "${CMAKE_CURRENT_BINARY_DIR}/CipherTraderConfig.cmake"
    "${CMAKE_CURRENT_BINARY_DIR}/CipherTraderConfigVersion.cmake"
    DESTINATION "${CMAKE_INSTALL_LIBDIR}/cmake/CipherTrader")

if(NOT CIPHER_SANITIZER AND NOT CIPHER_COVERAGE)
    add_test(NAME install_consumer
        COMMAND "${CMAKE_COMMAND}"
            -DCIPHER_SOURCE_DIR=${CMAKE_CURRENT_SOURCE_DIR}
            -DCIPHER_BINARY_DIR=${CMAKE_CURRENT_BINARY_DIR}
            -DCIPHER_TOOLCHAIN_FILE=${CIPHER_CONAN_TOOLCHAIN}
            -P "${CMAKE_CURRENT_SOURCE_DIR}/tests/cmake/install_consumer_test.cmake")
endif()
