add_library(cipher_core STATIC
    src/build_info.cpp
    src/canonical.cpp
    src/config.cpp
    src/digest.cpp)
add_library(cipher::core ALIAS cipher_core)
set_target_properties(cipher_core PROPERTIES EXPORT_NAME core)
target_include_directories(cipher_core PUBLIC
    $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
    $<INSTALL_INTERFACE:include>)
target_compile_definitions(cipher_core PRIVATE
    CIPHER_VERSION="${PROJECT_VERSION}-dev"
    CIPHER_COMPILER="${CMAKE_CXX_COMPILER_ID} ${CMAKE_CXX_COMPILER_VERSION}")
cipher_apply_project_options(cipher_core PRIVATE)
