add_executable(cipher_unit_tests
    core/build_info_test.cpp
    core/id_error_test.cpp
    core/canonical_config_test.cpp
    core/bounded_test.cpp
    time/timestamp_clock_test.cpp
    time/calendar_test.cpp
    numeric/decimal_property_test.cpp
    numeric/statistics_dsp_test.cpp
    rng/philox_stream_test.cpp
    simd/dispatch_test.cpp
    security/secret_artifact_test.cpp
    event/envelope_registry_test.cpp
    observability/logger_test.cpp)
target_link_libraries(cipher_unit_tests PRIVATE
    cipher_numeric
    cipher_rng
    cipher_simd
    cipher_security
    cipher_event
    cipher_observability
    GTest::gtest_main)
target_include_directories(cipher_unit_tests PRIVATE "${CMAKE_CURRENT_SOURCE_DIR}")
cipher_apply_project_options(cipher_unit_tests PRIVATE)

include(GoogleTest)
gtest_discover_tests(cipher_unit_tests)
