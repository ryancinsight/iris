//! Analytic scatter camera and painted-marker selection fixtures.

use aequitas::systems::si::{
    dimensions::Dimensionless as D,
    quantities::Angle,
    units::{One, Radian},
};
use iris::plot::{Pitch, ProjectedMarker, ScatterCamera, ScatterDomain, Yaw, frontmost_marker};

fn domain() -> ScatterDomain {
    ScatterDomain::from_display_points::<D, One>(&[[-1.0; 3], [1.0; 3]]).expect("cube")
}

#[test]
fn cardinal_camera_rotations_preserve_pixel_orientation_and_depth() {
    let center = [100.0, 100.0];
    let point = [1.0, -1.0, 1.0];
    let cases = [
        ([0.0, 1.0], [0.0, 1.0], [140.0, 60.0], 0.5),
        ([1.0, 0.0], [0.0, 1.0], [140.0, 60.0], -0.5),
        ([1.0, 0.0], [1.0, 0.0], [140.0, 140.0], -0.5),
        ([0.0, 1.0], [-1.0, 0.0], [140.0, 140.0], 0.5),
    ];
    for (yaw, pitch, pixels, depth) in cases {
        let camera = ScatterCamera::from_sin_cos(yaw, pitch, center, 80.0).expect("camera");
        let marker = camera.project(domain(), 7, point).expect("projection");
        assert_eq!(marker.index(), 7);
        assert_eq!(marker.pixels().map(f64::to_bits), pixels.map(f64::to_bits));
        assert_eq!(marker.depth().to_bits(), f64::to_bits(depth));
    }
}

#[test]
fn camera_reuses_aspect_preserving_domain_and_rejects_bad_inputs() {
    let domain =
        ScatterDomain::from_display_points::<D, One>(&[[0.0; 3], [8.0, 4.0, 2.0]]).expect("domain");
    let camera =
        ScatterCamera::from_sin_cos([0.0, 1.0], [0.0, 1.0], [50.0, 40.0], 80.0).expect("camera");
    let point = camera.project(domain, 3, [8.0, 4.0, 2.0]).expect("point");
    assert_eq!(
        point.pixels().map(f64::to_bits),
        [90.0_f64, 30.0].map(f64::to_bits)
    );
    assert_eq!(point.depth().to_bits(), (-0.25_f64).to_bits());
    assert!(camera.project(domain, 0, [f64::NAN, 0.0, 0.0]).is_none());
    for bad_yaw in [[0.0, 0.0], [1.0, 1.0], [f64::NAN, 1.0]] {
        assert!(ScatterCamera::from_sin_cos(bad_yaw, [0.0, 1.0], [0.0; 2], 1.0).is_none());
    }
    assert!(ScatterCamera::from_sin_cos([0.0, 1.0], [0.0, -1.0], [0.0; 2], 1.0).is_none());
    assert!(ScatterCamera::from_sin_cos([0.0, 1.0], [0.0, 1.0], [0.0; 2], 0.0).is_none());
}

#[test]
fn frontmost_hit_matches_painter_order_not_nearest_center() {
    let marker = |index, pixels, depth| ProjectedMarker::new(index, pixels, depth).expect("marker");
    let mut markers = [
        marker(0, [0.0, 0.0], -1.0),
        marker(4, [3.0, 4.0], 1.0),
        marker(7, [0.0, 0.0], 1.0),
        marker(9, [6.0, 0.0], 2.0),
    ];
    assert_eq!(
        frontmost_marker(&markers, [0.0; 2], 5.0).map(ProjectedMarker::index),
        Some(7)
    );
    markers.sort_unstable_by(ProjectedMarker::painter_order);
    assert_eq!(markers.map(ProjectedMarker::index), [0, 4, 7, 9]);
    assert_eq!(
        frontmost_marker(&markers[..2], [0.0; 2], 5.0).map(ProjectedMarker::index),
        Some(4)
    );
    assert_eq!(
        frontmost_marker(&markers[..2], [0.0; 2], 4.0).map(ProjectedMarker::index),
        Some(0)
    );
    assert!(frontmost_marker(&markers, [f64::NAN, 0.0], 5.0).is_none());
    assert!(frontmost_marker(&markers, [0.0; 2], 0.0).is_none());
}

#[test]
fn depth_ties_and_large_pixel_radii_are_range_safe() {
    let a = ProjectedMarker::new(3, [0.0; 2], -0.0).expect("marker");
    let b = ProjectedMarker::new(2, [0.0; 2], 0.0).expect("marker");
    assert_eq!(frontmost_marker(&[a, b], [0.0; 2], 1.0), Some(a));
    let diagonal = ProjectedMarker::new(1, [f64::MAX; 2], 0.0).expect("marker");
    assert!(frontmost_marker(&[diagonal], [0.0; 2], f64::MAX).is_none());
    let boundary = ProjectedMarker::new(1, [f64::MAX, 0.0], 0.0).expect("marker");
    assert_eq!(
        frontmost_marker(&[boundary], [0.0; 2], f64::MAX),
        Some(boundary)
    );
}

#[cfg(feature = "std")]
#[test]
fn angle_constructor_matches_exact_zero_angle_basis() {
    let a = ScatterCamera::from_angle_quantities(
        Yaw {
            angle: Angle::from_unit::<Radian>(0.0),
        },
        Pitch {
            angle: Angle::from_unit::<Radian>(0.0),
        },
        [50.0; 2],
        80.0,
    )
    .expect("angles");
    let b = ScatterCamera::from_sin_cos([0.0, 1.0], [0.0, 1.0], [50.0; 2], 80.0).expect("basis");
    assert_eq!(
        a.project(domain(), 0, [1.0; 3]),
        b.project(domain(), 0, [1.0; 3])
    );
    assert!(
        ScatterCamera::from_angle_quantities(
            Yaw {
                angle: Angle::from_unit::<Radian>(0.0),
            },
            Pitch {
                angle: Angle::from_unit::<Radian>(core::f64::consts::PI),
            },
            [0.0; 2],
            1.0,
        )
        .is_none()
    );
}

#[test]
fn projected_axes_form_a_right_handed_frame() {
    for (yaw, pitch) in [
        ([0.0, 1.0], [0.0, 1.0]),
        ([1.0, 0.0], [-1.0, 0.0]),
        ([-0.6, 0.8], [0.8, 0.6]),
        ([0.8, -0.6], [-0.6, 0.8]),
    ] {
        let camera = ScatterCamera::from_sin_cos(yaw, pitch, [0.0; 2], 2.0).expect("camera");
        let basis = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mapped = basis.map(|axis| camera.project(domain(), 0, axis).expect("projected axis"));
        let right = mapped.map(|marker| marker.pixels()[0]);
        let up = mapped.map(|marker| -marker.pixels()[1]);
        let toward = mapped.map(|marker| 2.0 * marker.depth());
        let cross = [
            right[1] * up[2] - right[2] * up[1],
            right[2] * up[0] - right[0] * up[2],
            right[0] * up[1] - right[1] * up[0],
        ];
        for (actual, expected) in cross.into_iter().zip(toward) {
            assert!((actual - expected).abs() <= 8.0 * f64::EPSILON);
        }
    }
}

#[test]
fn overlapped_points_paint_and_hit_the_visible_side() {
    for (yaw, pitch, near_point) in [
        ([0.0, 1.0], [0.0, 1.0], [0.0, -1.0, 0.0]),
        ([1.0, 0.0], [0.0, 1.0], [-1.0, 0.0, 0.0]),
        ([0.0, 1.0], [1.0, 0.0], [0.0, 0.0, -1.0]),
    ] {
        let center = [20.0; 2];
        let camera = ScatterCamera::from_sin_cos(yaw, pitch, center, 2.0).expect("camera");
        let near = camera.project(domain(), 0, near_point).expect("near");
        let far = camera
            .project(domain(), 1, near_point.map(core::ops::Neg::neg))
            .expect("far");
        assert_eq!(
            near.pixels().map(f64::to_bits),
            far.pixels().map(f64::to_bits)
        );
        let mut markers = [near, far];
        markers.sort_unstable_by(ProjectedMarker::painter_order);
        assert_eq!(markers.map(ProjectedMarker::index), [1, 0]);
        assert_eq!(frontmost_marker(&markers, center, 1.0), Some(near));
    }
}
