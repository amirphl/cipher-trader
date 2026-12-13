cipher_add_fuzzer(cipher_id_fuzz id_fuzz.cpp)
target_link_libraries(cipher_id_fuzz PRIVATE cipher_core)
add_test(NAME fuzz.id COMMAND cipher_id_fuzz -runs=100)

cipher_add_fuzzer(cipher_decimal_fuzz decimal_fuzz.cpp)
target_link_libraries(cipher_decimal_fuzz PRIVATE cipher_numeric)
add_test(NAME fuzz.decimal COMMAND cipher_decimal_fuzz -runs=100)

cipher_add_fuzzer(cipher_timestamp_fuzz timestamp_fuzz.cpp)
target_link_libraries(cipher_timestamp_fuzz PRIVATE cipher_core cipher_time)
add_test(NAME fuzz.timestamp COMMAND cipher_timestamp_fuzz -runs=100)
