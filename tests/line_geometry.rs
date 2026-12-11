//! Analytic line path, clipping, and selection fixtures.

use iris::{
    plot::{LineDomain, LineHit, LineSegment, PlotViewport},
    view::SeriesView,
};

fn segment(index: usize, start: [f64; 2], end: [f64; 2]) -> LineSegment {
    LineSegment {
        start_index: index,
        start,
        end,
    }
}

#[test]
fn missing_pairs_break_paths_without_reordering_source_indices() {
    let x = [0.0, 1.0, 2.0, 3.0, 4.0];
    let y = [0.0, 1.0, f64::NAN, 3.0, 4.0];
    let lines = [SeriesView::new("line", &x, &y).expect("pairs")];
    let domain = LineDomain::from_series(&lines);
    let actual: Vec<_> = domain
        .segments(&lines[0], PlotViewport::identity())
        .collect();
    assert_eq!(
        actual,
        [
            segment(0, [0.0, 0.0], [0.25, 0.25]),
            segment(3, [0.75, 0.75], [1.0, 1.0]),
        ]
    );
}

#[test]
fn viewport_clips_crossing_segments_and_rejects_offscreen_segments() {
    let x = [0.0, 4.0];
    let y = [0.0, 4.0];
    let lines = [SeriesView::new("diagonal", &x, &y).expect("pairs")];
    let domain = LineDomain::from_series(&lines);
    let view = PlotViewport::new([0.25, 0.25], 2.0).expect("view");
    assert_eq!(
        domain.segments(&lines[0], view).collect::<Vec<_>>(),
        [segment(0, [0.0; 2], [1.0; 2])]
    );
    let view = PlotViewport::new([0.0, 0.75], 4.0).expect("view");
    assert_eq!(domain.segments(&lines[0], view).count(), 0);
    let view = PlotViewport::new([1e12, 0.0], 1.0).expect("far pan");
    assert_eq!(domain.segments(&lines[0], view).count(), 0);
}

#[test]
fn extreme_ranges_and_constant_axes_remain_finite() {
    let x = [-f64::MAX, 0.0, f64::MAX];
    let y = [7.0; 3];
    let lines = [SeriesView::new("extreme", &x, &y).expect("pairs")];
    let domain = LineDomain::from_series(&lines);
    assert_eq!(
        domain
            .segments(&lines[0], PlotViewport::identity())
            .collect::<Vec<_>>(),
        [
            segment(0, [0.0, 0.5], [0.5, 0.5]),
            segment(1, [0.5, 0.5], [1.0, 0.5]),
        ]
    );
}

#[test]
fn nearest_sample_uses_display_aspect_visibility_and_stable_indices() {
    let a = [0.0, 1.0, 2.0];
    let b = [0.0, 1.0, 2.0];
    let lines = [
        SeriesView::new("first", &a, &b).expect("pairs"),
        SeriesView::new("second", &a, &b).expect("pairs"),
    ];
    let domain = LineDomain::from_series(&lines);
    let view = PlotViewport::identity();
    let hit = |series| LineHit {
        series,
        sample: 1,
        point: [1.0, 1.0],
    };
    assert_eq!(
        domain.nearest_sample(&lines, view, [200, 100], [104.0, 53.0], 5.0, |_| true),
        Some(hit(0))
    );
    assert_eq!(
        domain.nearest_sample(&lines, view, [200, 100], [104.0, 53.0], 5.0, |i| i == 1),
        Some(hit(1))
    );
    assert!(
        domain
            .nearest_sample(&lines, view, [200, 100], [104.0, 53.0], 4.0, |_| true)
            .is_none()
    );
    let pan = PlotViewport::new([0.51, 0.0], 1.0).expect("pan");
    assert!(
        domain
            .nearest_sample(&lines, pan, [200, 100], [0.0, 50.0], 5.0, |_| true)
            .is_none()
    );
}
