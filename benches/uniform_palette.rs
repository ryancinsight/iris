//! Full-color palette sampling into a reusable display buffer.
use core::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use iris::color::map::{Inferno, Magma, Plasma, Turbo, Viridis};
use iris::color::{ColorMap, Normalized, Rgba};

fn measure<M: ColorMap>(criterion: &mut Criterion, name: &str, map: M, field: &[Normalized]) {
    let mut pixels = vec![map.sample(field[0]); field.len()];
    let mut group = criterion.benchmark_group("uniform_rgb");
    group.throughput(Throughput::Elements(
        u64::try_from(field.len()).expect("invariant: a slice length fits u64"),
    ));
    group.bench_function(name, |b| {
        b.iter(|| {
            for (pixel, &value) in pixels.iter_mut().zip(black_box(field)) {
                *pixel = map.sample(value);
            }
            black_box::<&[Rgba]>(&pixels);
        });
    });
    group.finish();
}

fn palettes(criterion: &mut Criterion) {
    // Bit reversal permutes 4096 dyadic coordinates across all intervals.
    let field: Vec<_> = (0..4096_u16)
        .map(|i| {
            Normalized::new(f32::from(i.reverse_bits() >> 4) / 4096.0)
                .expect("dyadic field coordinate is in the unit interval")
        })
        .collect();
    measure(criterion, "Plasma", Plasma, &field);
    measure(criterion, "Viridis", Viridis, &field);
    measure(criterion, "Inferno", Inferno, &field);
    measure(criterion, "Magma", Magma, &field);
    measure(criterion, "Turbo", Turbo, &field);
}

criterion_group! {
    name = benches;
    config = Criterion::default().warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(2)).sample_size(40);
    targets = palettes
}
criterion_main!(benches);
