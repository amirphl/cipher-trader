use cipher_core::{CanonicalWriter, sha256};
use cipher_numeric::Decimal;
use cipher_rng::Philox4x32_10;
use cipher_simd::scalar_sum;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn decimal_add(criterion: &mut Criterion) {
    let left = Decimal::parse("123.45").unwrap();
    let right = Decimal::parse("6.789").unwrap();
    criterion.bench_function("decimal_add", |bencher| {
        bencher.iter(|| black_box(left.checked_add(right)));
    });
}

fn canonical_encoding(criterion: &mut Criterion) {
    criterion.bench_function("canonical_encoding", |bencher| {
        bencher.iter(|| {
            let mut writer = CanonicalWriter::new();
            writer.u64(42);
            writer.text("deterministic").unwrap();
            black_box(writer.bytes().len());
        });
    });
}

fn philox_indexed(criterion: &mut Criterion) {
    let mut counter = 0_u64;
    criterion.bench_function("philox_indexed", |bencher| {
        bencher.iter(|| {
            let output = Philox4x32_10::draw([counter as u32, 0, 0, 0], [1, 2]);
            counter = counter.wrapping_add(1);
            black_box(output[0]);
        });
    });
}

fn scalar_sum_benchmark(criterion: &mut Criterion) {
    let values = vec![0.25; 1024];
    criterion.bench_function("scalar_sum", |bencher| {
        bencher.iter(|| black_box(scalar_sum(black_box(&values))));
    });
}

fn sha256_benchmark(criterion: &mut Criterion) {
    let input = [0_u8; 1024];
    criterion.bench_function("sha256", |bencher| {
        bencher.iter(|| black_box(sha256(black_box(&input))));
    });
}

criterion_group!(
    foundation,
    decimal_add,
    canonical_encoding,
    philox_indexed,
    scalar_sum_benchmark,
    sha256_benchmark
);
criterion_main!(foundation);
