add_executable(cipher_benchmarks foundation_benchmark.cpp)
target_link_libraries(cipher_benchmarks PRIVATE cipher_core benchmark::benchmark)
cipher_apply_project_options(cipher_benchmarks PRIVATE)
add_test(NAME foundation_benchmark_smoke COMMAND cipher_benchmarks --benchmark_min_time=0.001 --benchmark_repetitions=1)
