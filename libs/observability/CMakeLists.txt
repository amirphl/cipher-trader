add_library(cipher_observability STATIC
    src/logger.cpp)
add_library(cipher::observability ALIAS cipher_observability)
set_target_properties(cipher_observability PROPERTIES EXPORT_NAME observability)
target_include_directories(cipher_observability PUBLIC
    $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
    $<INSTALL_INTERFACE:include>)
target_link_libraries(cipher_observability PRIVATE ${CIPHER_FMT_LIBRARIES} ${CIPHER_SPDLOG_LIBRARIES})
target_compile_definitions(cipher_observability PRIVATE SPDLOG_FMT_EXTERNAL)
target_include_directories(cipher_observability SYSTEM PRIVATE ${fmt_INCLUDE_DIRS} ${spdlog_INCLUDE_DIRS})
cipher_apply_project_options(cipher_observability PRIVATE)
