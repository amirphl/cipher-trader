cmake_minimum_required(VERSION 3.25)

project(cipher_trader VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

include(GNUInstallDirs)
list(APPEND CMAKE_MODULE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/cmake")
include(ProjectOptions)
include(CompilerWarnings)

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

enable_testing()

add_subdirectory(libs/core)
add_subdirectory(libs/observability)
add_subdirectory(apps/cipher)

add_subdirectory(tests/unit)

include(CMakePackageConfigHelpers)

install(TARGETS cipher_core cipher_observability cipher_cli
    EXPORT CipherTraderTargets
    ARCHIVE DESTINATION "${CMAKE_INSTALL_LIBDIR}"
    RUNTIME DESTINATION "${CMAKE_INSTALL_BINDIR}"
    INCLUDES DESTINATION "${CMAKE_INSTALL_INCLUDEDIR}")
install(DIRECTORY libs/core/include/ libs/observability/include/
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

add_test(NAME install_consumer
    COMMAND "${CMAKE_COMMAND}"
        -DCIPHER_SOURCE_DIR=${CMAKE_CURRENT_SOURCE_DIR}
        -DCIPHER_BINARY_DIR=${CMAKE_CURRENT_BINARY_DIR}
        -P "${CMAKE_CURRENT_SOURCE_DIR}/tests/cmake/install_consumer_test.cmake")
