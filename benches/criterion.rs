//! Criterion benchmarks, an alternative to the hand-rolled `bench` module.
//!
//! Run all:          cargo bench --bench criterion
//! Run one group:    cargo bench --bench criterion -- day1
//! HTML reports end up in target/criterion/report/index.html

use std::hint::black_box;

use advent_of_code::{
    day1, day2,
    day3::{num_squares, num_squares_rot},
    day5::{Operation, microwave_sum, microwave_sum_capped},
};
use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use rand::RngExt;

/// A named function under test: receives the generated input and calls the tested function
type Case<'a, I, R> = (&'a str, &'a mut dyn FnMut(I) -> R);

/// Benchmarks each case at each input size, as one Criterion group.
///
/// `generate` builds a fresh random input of the given size for every iteration.
/// It runs in Criterion's untimed setup step (`iter_batched`), so only the call
/// to the case itself is measured.
fn compare<I, R>(
    c: &mut Criterion,
    group_name: &str,
    sizes: &[usize],
    mut generate: impl FnMut(usize) -> I,
    cases: &mut [Case<I, R>],
) {
    let mut group = c.benchmark_group(group_name);

    for &size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        for (name, case) in cases.iter_mut() {
            group.bench_with_input(BenchmarkId::new(*name, size), &size, |b, &size| {
                b.iter_batched(
                    || black_box(generate(size)),
                    |input| black_box(case(input)),
                    BatchSize::LargeInput,
                )
            });
        }
    }

    group.finish();
}

fn day1_benches(c: &mut Criterion) {
    const N: usize = 3;
    let mut rng = rand::rng();

    compare(
        c,
        "day1",
        &[2_018, 100_000, 1_000_000],
        |size| -> Vec<i32> { (0..size).map(|_| rng.random_range(100..999)).collect() },
        &mut [("multiply_n", &mut |v| day1::multiply_n(v, N, true))],
    );
}

fn day2_benches(c: &mut Criterion) {
    let mut rng = rand::rng();
    let mut commands = |size| -> Vec<char> {
        (0..size)
            .map(|_| day2::index_to_char(rng.random_range(0..6)))
            .collect()
    };

    compare(
        c,
        "day2_distance",
        &[65_025],
        &mut commands,
        &mut [("distance_travelled", &mut day2::distance_travelled)],
    );

    compare(
        c,
        "day2_max_distance",
        &[65_025],
        &mut commands,
        &mut [
            ("max_distance_travelled", &mut day2::max_distance_travelled),
            (
                "max_distance_travelled_slow",
                &mut day2::max_distance_travelled_slow,
            ),
        ],
    );
}

fn day3_benches(c: &mut Criterion) {
    let mut rng = rand::rng();

    let mut generator = |size: usize| -> Vec<Vec<bool>> {
        (0..size.isqrt())
            .map(|_| (0..size.isqrt()).map(|_| rng.random_bool(0.5)).collect())
            .collect()
    };

    compare(
        c,
        "num_squares",
        &[10, 20, 40, 80],
        &mut generator,
        &mut [("num_squares", &mut |v| num_squares(v))],
    );

    compare(
        c,
        "num_squares_rot",
        &[10, 20, 40, 80],
        &mut generator,
        &mut [("num_squares_rot", &mut |v| num_squares_rot(v))],
    );
}

fn day5_benches(c: &mut Criterion) {
    let mut rng = rand::rng();

    // `size` random buttons, each variant equally likely. Divide never gets 0
    // so it can't panic; the other digits use the full 0..=9 range.
    let mut generator = |size: usize| -> Vec<Operation> {
        (0..size)
            .map(|_| match rng.random_range(0..6) {
                0 => Operation::Append(rng.random_range(0..=9)),
                1 => Operation::Multiply(rng.random_range(0..=9)),
                2 => Operation::Divide(rng.random_range(1..=9)),
                3 => Operation::Replace(rng.random_range(0..=9), rng.random_range(0..=9)),
                4 => Operation::Octal,
                _ => Operation::Backspace,
            })
            .collect()
    };

    compare(
        c,
        "microwave_sum",
        &[9, 20, 40, 80],
        &mut generator,
        &mut [("microwave_sum", &mut |v| microwave_sum(v))],
    );

    compare(
        c,
        "microwave_sum_capped",
        &[9],
        &mut generator,
        &mut [("microwave_sum_capped", &mut |v| microwave_sum_capped(v))],
    );
}

criterion_group!(benches, day5_benches);
criterion_main!(benches);
