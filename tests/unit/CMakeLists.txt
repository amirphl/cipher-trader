add_executable(cipher_unit_tests
    core/build_info_test.cpp
    observability/logger_test.cpp)
target_link_libraries(cipher_unit_tests PRIVATE
    cipher_core
    cipher_observability
    GTest::gtest_main)
target_include_directories(cipher_unit_tests PRIVATE "${CMAKE_CURRENT_SOURCE_DIR}")
cipher_apply_project_options(cipher_unit_tests PRIVATE)

include(GoogleTest)
gtest_discover_tests(cipher_unit_tests)
