//! Freeze the public control colors and the scalar interpolation rule.
use iris::color::map::{Inferno, Magma, Plasma, Turbo, Viridis};
use iris::color::{ColorMap, Normalized};
use tracing::info_span;
use tracing_subscriber::fmt::format::FmtSpan;

fn check<M: ColorMap>(map: M, colors: &[[f32; 3]]) {
    let _map = info_span!("palette", strategy = std::any::type_name::<M>()).entered();
    let (knots, inputs) = info_span!("arrange").in_scope(|| {
        let last = u16::try_from(colors.len() - 1).expect("small reference grid");
        let knots: Vec<_> = (0..=last).map(|i| f32::from(i) / f32::from(last)).collect();
        let mut inputs: Vec<_> = (0..=4096_u16).map(|i| f32::from(i) / 4096.0).collect();
        inputs.extend([
            -0.0,
            f32::from_bits(1),
            f32::MIN_POSITIVE.next_down(),
            f32::MIN_POSITIVE,
        ]);
        for &knot in &knots {
            inputs.extend(
                [knot.next_down(), knot, knot.next_up()]
                    .into_iter()
                    .filter(|v| (0.0..=1.0).contains(v)),
            );
        }
        (knots, inputs)
    });
    let observed: Vec<_> = info_span!("act").in_scope(|| {
        inputs
            .iter()
            .map(|&v| {
                map.sample(Normalized::new(v).expect("reference input lies in the unit interval"))
                    .channels()
                    .map(f32::to_bits)
            })
            .collect()
    });
    info_span!("assert").in_scope(|| {
        for (v, actual) in inputs.into_iter().zip(observed) {
            // Linear scan and divide by explicit knot spacing, independently of the production index.
            let rgb = if let Some(i) = knots.iter().position(|&x| x > v) {
                let f = (v - knots[i - 1]) / (knots[i] - knots[i - 1]);
                std::array::from_fn(|c| colors[i - 1][c] + f * (colors[i][c] - colors[i - 1][c]))
            } else {
                colors[colors.len() - 1]
            };
            let [r, g, b]: [f32; 3] = rgb;
            assert_eq!(
                actual,
                [r, g, b, 1.0].map(f32::to_bits),
                "{} at {v:e}",
                std::any::type_name::<M>()
            );
        }
    });
}

#[test]
#[expect(
    clippy::approx_constant,
    reason = "0.318 is a published Turbo channel value"
)]
fn uniform_maps_preserve_every_channel_at_knots_neighbors_and_interiors() {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    let _trace = tracing::subscriber::set_default(subscriber);
    check(
        Plasma,
        &[
            [0.050, 0.030, 0.530],
            [0.250, 0.010, 0.830],
            [0.800, 0.130, 0.550],
            [0.960, 0.520, 0.160],
            [0.940, 0.975, 0.130],
        ],
    );
    check(
        Viridis,
        &[
            [0.267, 0.005, 0.329],
            [0.128, 0.407, 0.549],
            [0.204, 0.636, 0.469],
            [0.632, 0.829, 0.195],
            [0.993, 0.906, 0.144],
        ],
    );
    check(
        Inferno,
        &[
            [0.001, 0.0, 0.014],
            [0.100, 0.031, 0.184],
            [0.276, 0.044, 0.397],
            [0.478, 0.066, 0.467],
            [0.659, 0.137, 0.432],
            [0.821, 0.268, 0.326],
            [0.937, 0.449, 0.208],
            [0.988, 0.653, 0.118],
            [0.988, 0.880, 0.381],
        ],
    );
    check(
        Magma,
        &[
            [0.001, 0.0, 0.014],
            [0.118, 0.051, 0.260],
            [0.304, 0.080, 0.437],
            [0.504, 0.119, 0.500],
            [0.689, 0.196, 0.483],
            [0.857, 0.328, 0.422],
            [0.974, 0.524, 0.384],
            [0.998, 0.730, 0.524],
            [0.987, 0.914, 0.764],
        ],
    );
    check(
        Turbo,
        &[
            [0.190, 0.073, 0.022],
            [0.230, 0.318, 0.545],
            [0.160, 0.519, 0.698],
            [0.214, 0.682, 0.634],
            [0.464, 0.801, 0.455],
            [0.739, 0.872, 0.260],
            [0.945, 0.869, 0.168],
            [0.990, 0.683, 0.085],
            [0.879, 0.314, 0.065],
        ],
    );
}
