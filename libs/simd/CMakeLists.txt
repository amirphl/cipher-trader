add_library(cipher_simd STATIC
    src/dispatch.cpp
    src/kernels.cpp)
add_library(cipher::simd ALIAS cipher_simd)
set_target_properties(cipher_simd PROPERTIES EXPORT_NAME simd)
target_include_directories(cipher_simd PUBLIC
    $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
    $<INSTALL_INTERFACE:include>)
target_link_libraries(cipher_simd PUBLIC cipher::core)
cipher_apply_project_options(cipher_simd PRIVATE)
