//! Independent scatter domain geometry fixtures.

use aequitas::systems::si::{dimensions::Dimensionless as D, units::One};
use iris::plot::ScatterDomain;

#[test]
fn complete_points_determine_the_aspect_preserving_domain() {
    let points = [
        [0.0, 0.0, 0.0],
        [8.0, 4.0, 2.0],
        [1000.0, f64::NAN, -1000.0],
    ];
    let domain = ScatterDomain::from_display_points::<D, One>(&points).expect("complete points");
    assert_eq!(
        domain.relative_spans().map(f64::to_bits),
        [1.0_f64, 0.5, 0.25].map(f64::to_bits)
    );
    assert_eq!(
        domain
            .position(points[1])
            .expect("finite")
            .map(f64::to_bits),
        [0.5_f64, 0.25, 0.125].map(f64::to_bits)
    );
    assert!(domain.position(points[2]).is_none());
    assert!(ScatterDomain::from_display_points::<D, One>(&points[2..]).is_none());
}

#[test]
fn tiny_and_overflowing_domains_keep_their_aspect_ratio() {
    let tiny = f64::from_bits(1);
    let domain =
        ScatterDomain::from_display_points::<D, One>(&[[0.0; 3], [tiny, tiny * 2.0, tiny * 4.0]])
            .expect("subnormal points");
    assert_eq!(
        domain.relative_spans().map(f64::to_bits),
        [0.25_f64, 0.5, 1.0].map(f64::to_bits)
    );
    let m = f64::MAX;
    let domain =
        ScatterDomain::from_display_points::<D, One>(&[[-m, -m * 0.5, 0.0], [m, m * 0.5, 0.0]])
            .expect("extreme points");
    assert_eq!(
        domain.relative_spans().map(f64::to_bits),
        [1.0_f64, 0.5, 0.0].map(f64::to_bits)
    );
    assert_eq!(
        domain
            .position([m, m * 0.5, 0.0])
            .expect("finite")
            .map(f64::to_bits),
        [0.5_f64, 0.25, 0.0].map(f64::to_bits)
    );
}

#[test]
fn singleton_domain_is_centered() {
    let point = [2.0, -3.0, 4.0];
    let domain = ScatterDomain::from_display_points::<D, One>(&[point]).expect("singleton");
    assert_eq!(
        domain.position(point).expect("finite").map(f64::to_bits),
        [0.0_f64; 3].map(f64::to_bits)
    );
}
