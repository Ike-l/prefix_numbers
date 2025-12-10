use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use rand::{RngCore, SeedableRng};
use rand::rngs::StdRng;

use prefix_numbers::largest_prefix;

fn random_vec(len: usize) -> Vec<u32> {
    let mut rng = StdRng::seed_from_u64(12_345);
    (0..len).map(|_| rng.next_u32()).collect()
}

fn random_input_bench(c: &mut Criterion) {
    let a = random_vec(10_000);
    let b = random_vec(10_000);

    c.bench_function("largest_prefix/random_10k", |bench| {
        bench.iter(|| {
            largest_prefix(black_box(&a), black_box(&b))
        })
    });
}

fn worst_case_input_bench(c: &mut Criterion) {
    // Create many values sharing long decimal prefixes: 42xxxxxx
    let a: Vec<u32> = (0..10_000).map(|i| 42_000_000 + (i % 10_000)).collect();
    let b: Vec<u32> = (0..10_000).map(|i| 42_000_000 + (i % 10_000)).collect();

    c.bench_function("largest_prefix/worst_case_10k", |bench| {
        bench.iter(|| {
            largest_prefix(black_box(&a), black_box(&b))
        })
    });
}

fn scaling_bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("largest_prefix/scaling");

    for size in [100, 1_000, 5_000, 10_000] {
        let a = random_vec(size);
        let b = random_vec(size);

        group.bench_with_input(format!("size_{size}"), &size, |bench, _| {
            bench.iter(|| {
                largest_prefix(black_box(&a), black_box(&b))
            })
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    random_input_bench,
    worst_case_input_bench,
    scaling_bench,
);
criterion_main!(benches);
