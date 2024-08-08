add_library(cipher_event STATIC
    src/envelope.cpp)
add_library(cipher::event ALIAS cipher_event)
set_target_properties(cipher_event PROPERTIES EXPORT_NAME event)
target_include_directories(cipher_event PUBLIC
    $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
    $<INSTALL_INTERFACE:include>)
target_link_libraries(cipher_event PUBLIC cipher::core cipher::time)
cipher_apply_project_options(cipher_event PRIVATE)
