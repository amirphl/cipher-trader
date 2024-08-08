add_library(cipher_rng STATIC
    src/philox.cpp
    src/stream.cpp
    src/transform.cpp)
add_library(cipher::rng ALIAS cipher_rng)
set_target_properties(cipher_rng PROPERTIES EXPORT_NAME rng)
target_include_directories(cipher_rng PUBLIC
    $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
    $<INSTALL_INTERFACE:include>)
target_link_libraries(cipher_rng PUBLIC cipher::core)
cipher_apply_project_options(cipher_rng PRIVATE)
