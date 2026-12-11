//! Analytic reference fixtures for finite plot domains.

use iris::plot::PlotRange;

fn equal(actual: Option<f64>, expected: f64) {
    assert_eq!(actual.map(f64::to_bits), Some(expected.to_bits()));
}

#[test]
fn finite_extent_ignores_missing_samples() {
    assert!(PlotRange::from_values([f64::NAN, f64::INFINITY]).is_none());
    assert!(PlotRange::new(2.0, 1.0).is_none());
    assert!(PlotRange::new(f64::NEG_INFINITY, 1.0).is_none());
    let range = PlotRange::from_values([f64::NAN, 3.0, -2.0, 7.0, f64::NEG_INFINITY])
        .expect("finite samples");
    assert_eq!(
        range.bounds().map(f64::to_bits),
        [-2.0_f64, 7.0].map(f64::to_bits)
    );
    equal(range.normalize(2.5), 0.5);
    equal(range.normalize(-3.0), 0.0);
    equal(range.normalize(8.0), 1.0);
    assert!(range.normalize(f64::NAN).is_none());
    assert!(range.value_at(-0.1).is_none());
    assert!(range.value_at(f64::INFINITY).is_none());
}

#[test]
fn constant_domains_are_centered_and_axes_remain_finite() {
    let range = PlotRange::new(7.0, 7.0).expect("constant");
    equal(range.normalize(7.0), 0.5);
    equal(range.value_at(0.25), 7.0);
    assert_eq!(
        range.expanded().bounds().map(f64::to_bits),
        [6.5_f64, 7.5].map(f64::to_bits)
    );
    for center in [f64::MAX, -f64::MAX, 0.0] {
        let [lo, hi] = PlotRange::new(center, center)
            .expect("finite")
            .expanded()
            .bounds();
        assert!(lo.is_finite() && hi.is_finite() && lo < hi);
        assert!(lo <= center && center <= hi);
    }
}

#[test]
fn normalization_handles_overflowing_span_and_subnormal_spacing() {
    let max = f64::MAX;
    let range = PlotRange::new(-max, max).expect("finite endpoints");
    for (value, fraction) in [
        (-max, 0.0),
        (-max * 0.5, 0.25),
        (0.0, 0.5),
        (max * 0.5, 0.75),
        (max, 1.0),
    ] {
        equal(range.normalize(value), fraction);
        equal(range.value_at(fraction), value);
    }
    let range = PlotRange::new(f64::from_bits(1), f64::from_bits(5)).expect("subnormal");
    equal(range.normalize(f64::from_bits(2)), 0.25);
    equal(range.normalize(f64::from_bits(3)), 0.5);
    equal(range.value_at(0.75), f64::from_bits(4));
}

#[test]
fn affine_coordinates_are_monotone_and_keep_endpoints() {
    for (lo, hi) in [(-7.0, 9.0), (2.0, 10.0), (-10.0, -2.0)] {
        let range = PlotRange::new(lo, hi).expect("ordered range");
        let mut previous = lo;
        for i in 0..=256_u16 {
            let fraction = f64::from(i) / 256.0;
            let value = range.value_at(fraction).expect("unit fraction");
            assert!(value >= previous && value <= hi);
            equal(range.normalize(value), fraction);
            previous = value;
        }
        equal(range.value_at(0.0), lo);
        equal(range.value_at(1.0), hi);
    }
}
