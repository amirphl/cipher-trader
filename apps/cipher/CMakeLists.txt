add_executable(cipher_cli
    main.cpp
    doctor.cpp)
add_executable(cipher::cli ALIAS cipher_cli)
target_include_directories(cipher_cli PRIVATE "${CMAKE_CURRENT_SOURCE_DIR}")
target_include_directories(cipher_cli SYSTEM PRIVATE ${CLI11_INCLUDE_DIRS} ${fmt_INCLUDE_DIRS})
target_link_libraries(cipher_cli PRIVATE
    cipher_core
    CLI11::CLI11
    ${CIPHER_FMT_LIBRARIES})
cipher_apply_project_options(cipher_cli PRIVATE)
set_target_properties(cipher_cli PROPERTIES
    EXPORT_NAME cli
    OUTPUT_NAME cipher
    RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/apps/cipher")

add_test(NAME cli.doctor COMMAND cipher_cli doctor)
add_test(NAME cli.doctor_json COMMAND cipher_cli doctor --output json)
