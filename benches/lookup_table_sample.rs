//! Direct color-map evaluation against `LookupTable` nearest-entry lookup.
//!
//! Each case sweeps the same `INPUTS` normalized values on a uniform grid over
//! `[0, 1]` and reduces the red channel, so every case does the same input work
//! and differs only in how the color is produced: `direct` calls
//! `ColorMap::sample` on the map, `table_<N>` indexes an `N`-entry
//! `LookupTable` built from it. Throughput is reported per element.
//!
//! Wall-clock budget: `CASES` benchmarks, each `WARM_UP_MS + MEASUREMENT_MS`,
//! bound the timed region by `TIMED_BUDGET_MS` (10.5 s), far below the 300 s
//! default suite bound. `cargo test --locked --bench lookup_table_sample` runs
//! each case once in `--test` mode, which proves build and execution only.

use core::hint::black_box;
use core::time::Duration;

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, Throughput, criterion_group, criterion_main};
use iris::color::map::{BlueRed, Grayscale, Turbo, Viridis};
use iris::color::{ColorMap, LookupTable, NamedColorMap, Normalized};

/// Inputs swept per iteration: a power of two that keeps the input slice at
/// 4 KiB, resident in L1 on every supported target, so input loads do not
/// dominate a case that costs a few nanoseconds per element.
const INPUTS: u16 = 1024;

/// Maps compared, in the order their groups run.
const MAPS: u64 = 5;

/// Cases per map: `direct` plus one per table resolution.
const CASES_PER_MAP: u64 = 3;

/// Total benchmarks in this binary.
const CASES: u64 = MAPS * CASES_PER_MAP;

/// Warm-up per case, in milliseconds.
const WARM_UP_MS: u64 = 200;

/// Measurement window per case, in milliseconds.
const MEASUREMENT_MS: u64 = 500;

/// Samples per case; Criterion's minimum is 10.
const SAMPLES: usize = 20;

/// Bound on the timed region of the whole binary, in milliseconds. Criterion
/// adds sample bookkeeping and analysis on top, so this bounds the timed
/// region, not the process.
const TIMED_BUDGET_MS: u64 = CASES * (WARM_UP_MS + MEASUREMENT_MS);

const _: () = assert!(
    TIMED_BUDGET_MS < 300_000,
    "the timed region must fit the 300 s default suite bound",
);

fn unit_grid() -> Vec<Normalized> {
    let last = f32::from(INPUTS - 1);
    (0..INPUTS)
        .map(|index| {
            Normalized::new(f32::from(index) / last)
                .expect("invariant: index / last lies in [0, 1] for index <= last")
        })
        .collect()
}

fn red_sum_direct<M: ColorMap>(map: M, inputs: &[Normalized]) -> f32 {
    inputs
        .iter()
        .map(|&value| map.sample(value).channels()[0])
        .sum()
}

fn red_sum_table<M: ColorMap, const N: usize>(
    table: &LookupTable<M, N>,
    inputs: &[Normalized],
) -> f32 {
    inputs
        .iter()
        .map(|&value| table.sample(value).channels()[0])
        .sum()
}

fn bench_map<M: ColorMap>(criterion: &mut Criterion, name: &str, map: M, inputs: &[Normalized]) {
    let mut group: BenchmarkGroup<'_, WallTime> = criterion.benchmark_group(name);
    group
        .throughput(Throughput::Elements(u64::from(INPUTS)))
        .warm_up_time(Duration::from_millis(WARM_UP_MS))
        .measurement_time(Duration::from_millis(MEASUREMENT_MS))
        .sample_size(SAMPLES);

    group.bench_function("direct", |bench| {
        bench.iter(|| red_sum_direct(black_box(map), black_box(inputs)));
    });

    let table_256 = LookupTable::<M, 256>::from_map(map);
    group.bench_function("table_256", |bench| {
        bench.iter(|| red_sum_table(black_box(&table_256), black_box(inputs)));
    });

    let table_4096 = LookupTable::<M, 4096>::from_map(map);
    group.bench_function("table_4096", |bench| {
        bench.iter(|| red_sum_table(black_box(&table_4096), black_box(inputs)));
    });

    group.finish();
}

fn lookup_table_sample(criterion: &mut Criterion) {
    let inputs = unit_grid();
    bench_map(criterion, "Grayscale", Grayscale, &inputs);
    bench_map(criterion, "BlueRed", BlueRed, &inputs);
    bench_map(criterion, "Viridis", Viridis, &inputs);
    bench_map(criterion, "Turbo", Turbo, &inputs);
    bench_map(
        criterion,
        "NamedColorMap_Viridis",
        NamedColorMap::Viridis,
        &inputs,
    );
}

criterion_group!(benches, lookup_table_sample);
criterion_main!(benches);
