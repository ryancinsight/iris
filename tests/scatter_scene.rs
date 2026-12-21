//! Analytic painted-scene and shared color regressions.

use aequitas::systems::si::{dimensions::Dimensionless, units::One};
use iris::{
    color::{NamedColorMap, Rgba, map::Viridis},
    plot::{
        AbscissaLabel, ColorScale, MarkerStyle, OrdinateLabel, PlotRange, PlotView, ScatterCamera,
        ScatterScene, ScatterX, ScatterY, ScatterZ,
    },
};

const SCALE: ColorScale<'_> = ColorScale::unitless("Pressure", NamedColorMap::Viridis);

fn scatter<'a>(title: &'a str, points: &'a [[f64; 3]], style: MarkerStyle<'a>) -> PlotView<'a> {
    PlotView::scatter_with_unit(
        title,
        ScatterX::<One>::new::<Dimensionless>("X"),
        ScatterY::<One>::new::<Dimensionless>("Y"),
        ScatterZ::<One>::new::<Dimensionless>("Z"),
        points,
        style,
    )
    .expect("view")
}

fn camera(center: [f64; 2], pixels_per_unit: f64) -> ScatterCamera {
    ScatterCamera::from_sin_cos([0.0, 1.0], [0.0, 1.0], center, pixels_per_unit).expect("camera")
}

#[test]
fn missing_frontmost_color_cannot_hide_a_visible_source_point() {
    let points = [
        [-1.0, 0.0, -1.0],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 0.0],
        [f64::NAN, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];
    let values = [0.0, 1.0, 0.25, f64::NAN, 0.5, 1.0, 0.75];
    let view = scatter(
        "points",
        &points,
        MarkerStyle::Scaled {
            values: &values,
            scale: SCALE,
            radius: 4,
        },
    );
    let scene = ScatterScene::new(view).expect("scene");
    let cam = camera([50.0; 2], 80.0);
    assert_eq!(scene.radius(), 4);
    assert_eq!(scene.color_range(), Some(PlotRange::unit()));
    let mut drawn: Vec<_> = scene.markers(cam, [100; 2]).collect();
    assert_eq!(
        drawn
            .iter()
            .map(|marker| marker.projected.index())
            .collect::<Vec<_>>(),
        [0, 1, 2, 4, 6]
    );
    assert_eq!(drawn[3].rgba, [33, 145, 140, 255]);
    drawn.sort_unstable_by(|a, b| a.projected.painter_order(&b.projected));
    assert_eq!(scene.hit(cam, [100; 2], [50.0; 2]), drawn.last().copied());
    let hit = scene.hit(cam, [100; 2], [50.0; 2]).expect("front marker");
    assert_eq!(hit.projected.index(), 6);
    assert_eq!(hit.rgba, [94, 201, 98, 255]);
    assert!(scene.hit(cam, [100; 2], [55.0, 50.0]).is_none());
}

#[test]
fn clip_uses_circle_intersection_and_retains_partial_edge_markers() {
    let points = [[0.0; 3]];
    let style = MarkerStyle::Solid {
        color: Rgba::new([1.0; 4]).expect("white"),
        radius: 2,
    };
    let view = scatter("point", &points, style);
    let scene = ScatterScene::new(view).expect("scene");
    let edge = camera([-1.0, 10.0], 1.0);
    assert_eq!(scene.markers(edge, [20; 2]).count(), 1);
    assert_eq!(
        scene
            .hit(edge, [20; 2], [0.0, 10.0])
            .expect("partial marker")
            .projected
            .index(),
        0
    );
    assert!(scene.hit(edge, [20; 2], [-1.0, 10.0]).is_none());
    assert_eq!(scene.markers(camera([-2.0; 2], 1.0), [20; 2]).count(), 0);
    assert_eq!(scene.markers(edge, [0, 20]).count(), 0);
}

#[test]
fn fully_transparent_and_empty_scenes_are_not_selectable() {
    let points = [[0.0; 3]];
    let style = MarkerStyle::Solid {
        color: Rgba::new([1.0, 1.0, 1.0, 0.0]).expect("transparent"),
        radius: 4,
    };
    let view = scatter("point", &points, style);
    let scene = ScatterScene::new(view).expect("scene");
    let cam = camera([10.0; 2], 1.0);
    assert!(scene.color_range().is_none());
    assert_eq!(scene.markers(cam, [20; 2]).count(), 0);
    assert!(scene.hit(cam, [20; 2], [10.0; 2]).is_none());
    let empty = scatter("empty", &[], style);
    assert_eq!(
        ScatterScene::new(empty)
            .expect("scene")
            .markers(cam, [20; 2])
            .count(),
        0
    );
    assert!(
        ScatterScene::new(PlotView::lines_with_units(
            "line",
            AbscissaLabel::<One>::new::<Dimensionless>("X"),
            OrdinateLabel::<One>::new::<Dimensionless>("Y"),
            &[],
        ))
        .is_none()
    );
}

#[test]
fn shared_color_law_handles_constant_extreme_and_missing_values() {
    let constant = PlotRange::new(7.0, 7.0).expect("constant");
    let extreme = PlotRange::new(-f64::MAX, f64::MAX).expect("range");
    for (range, value) in [(constant, 7.0), (extreme, 0.0)] {
        assert_eq!(
            range.color(Viridis, value).expect("color").to_rgba8(),
            [33, 145, 140, 255]
        );
        assert!(range.color(Viridis, f64::NAN).is_none());
        assert!(range.color(Viridis, f64::INFINITY).is_none());
    }
}
