#include <benchmark/benchmark.h>
#include <cipher/core/canonical.hpp>
#include <cipher/core/digest.hpp>
#include <cipher/numeric/decimal.hpp>
#include <cipher/rng/philox.hpp>
#include <cipher/simd/kernels.hpp>

#include <array>
#include <cstddef>
#include <vector>

static void bm_decimal_add(benchmark::State& state) {
    const auto left = cipher::numeric::Decimal::parse("123.45");
    const auto right = cipher::numeric::Decimal::parse("6.789");
    for (const auto _ : state) {
        const auto result = left->add(*right);
        benchmark::DoNotOptimize(result);
    }
}

static void bm_canonical_encoding(benchmark::State& state) {
    for (const auto _ : state) {
        cipher::core::CanonicalWriter writer;
        writer.u64(42);
        (void)writer.text("deterministic");
        const auto size = writer.bytes().size();
        benchmark::DoNotOptimize(size);
    }
}

static void bm_philox_indexed(benchmark::State& state) {
    std::uint64_t counter = 0;
    for (const auto _ : state) {
        const auto output = cipher::rng::Philox4x32_10::draw(
            {static_cast<std::uint32_t>(counter++), 0, 0, 0}, {1, 2});
        benchmark::DoNotOptimize(output[0]);
    }
}

static void bm_scalar_sum(benchmark::State& state) {
    const std::vector<double> values(1024, 0.25);
    for (const auto _ : state) {
        const auto sum = cipher::simd::scalar_sum(values);
        benchmark::DoNotOptimize(sum);
    }
}

static void bm_sha256(benchmark::State& state) {
    const std::array<std::byte, 1024> input{};
    for (const auto _ : state) {
        const auto digest = cipher::core::sha256(input);
        benchmark::DoNotOptimize(digest);
    }
}

BENCHMARK(bm_decimal_add);
BENCHMARK(bm_canonical_encoding);
BENCHMARK(bm_philox_indexed);
BENCHMARK(bm_scalar_sum);
BENCHMARK(bm_sha256);
BENCHMARK_MAIN();
