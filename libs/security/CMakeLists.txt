add_library(cipher_security STATIC
    src/secret.cpp
    src/artifact.cpp)
add_library(cipher::security ALIAS cipher_security)
set_target_properties(cipher_security PROPERTIES EXPORT_NAME security)
target_include_directories(cipher_security PUBLIC
    $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
    $<INSTALL_INTERFACE:include>)
target_link_libraries(cipher_security PUBLIC cipher::core)
cipher_apply_project_options(cipher_security PRIVATE)
