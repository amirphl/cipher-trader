add_library(cipher_numeric STATIC
    src/decimal.cpp
    src/statistics.cpp
    src/dsp.cpp)
add_library(cipher::numeric ALIAS cipher_numeric)
set_target_properties(cipher_numeric PROPERTIES EXPORT_NAME numeric)
target_include_directories(cipher_numeric PUBLIC
    $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
    $<INSTALL_INTERFACE:include>)
target_link_libraries(cipher_numeric PUBLIC cipher::core)
cipher_apply_project_options(cipher_numeric PRIVATE)
