add_library(cipher_time STATIC
    src/timestamp.cpp
    src/clock.cpp
    src/calendar.cpp)
add_library(cipher::time ALIAS cipher_time)
set_target_properties(cipher_time PROPERTIES EXPORT_NAME time)
target_include_directories(cipher_time PUBLIC
    $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
    $<INSTALL_INTERFACE:include>)
target_link_libraries(cipher_time PUBLIC cipher::core)
cipher_apply_project_options(cipher_time PRIVATE)
