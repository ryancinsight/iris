//! Shared scientific view admission and borrowed-storage regressions.

use aequitas::systems::si::{
    dimensions::{Dimensionless, Pressure, Time},
    units::{One, Pascal, Second},
};
use aequitas::unit::LinearUnit;
use core::ptr;
use iris::{
    color::{NamedColorMap, Rgba},
    plot::{
        AbscissaLabel, ColorScale, HorizontalAxis, MarkerStyle, MeasuredColorScale, OrdinateLabel,
        PlotDataError, PlotKind, PlotView, ScatterX, ScatterY, ScatterZ, VerticalAxis,
    },
    view::{ScalarFieldView, SeriesView},
};

const SCALE: MeasuredColorScale<'_> =
    ColorScale::of::<Pressure, Pascal>("Pressure", NamedColorMap::Viridis);

fn scatter_names<'a>() -> (ScatterX<'a, One>, ScatterY<'a, One>, ScatterZ<'a, One>) {
    (
        ScatterX::new::<Dimensionless>("X"),
        ScatterY::new::<Dimensionless>("Y"),
        ScatterZ::new::<Dimensionless>("Z"),
    )
}

#[test]
fn line_view_preserves_original_pairs_and_labels() {
    let x = [0.0, 1.0];
    let y = [f64::NAN, -0.0];
    let series = [SeriesView::new("pressure", &x, &y).expect("series")];
    let view = PlotView::lines_with_units(
        "time history",
        AbscissaLabel::<Second>::new("Time"),
        OrdinateLabel::<Pascal>::new::<Pressure>("Pressure"),
        &series,
    );
    assert_eq!(view.title(), "time history");
    let PlotKind::Lines {
        labels,
        series: admitted,
    } = view.kind()
    else {
        panic!("expected lines");
    };
    assert_eq!(labels, ["Time", "Pressure"]);
    let units = view.axis_units();
    assert_eq!(
        [units[0], units[1]],
        [
            <Second as LinearUnit<Time>>::SYMBOL,
            <Pascal as LinearUnit<Pressure>>::SYMBOL,
        ]
    );
    assert!(ptr::eq(admitted, series.as_slice()));
    assert!(ptr::eq(admitted[0].coordinates(), x.as_slice()));
    assert!(ptr::eq(admitted[0].samples(), y.as_slice()));
    assert_eq!(admitted[0].samples()[1].to_bits(), (-0.0_f64).to_bits());
    assert!(admitted[0].samples()[0].is_nan());
}

#[test]
fn heatmap_view_preserves_axis_and_field_storage() {
    let x = [1.0, 3.0, 9.0];
    let y = [1.0, 3.0];
    let values = [0.0, 0.25, 0.5, 0.75, 1.0, f64::NAN];
    let field = ScalarFieldView::new(&values, [2, 3]).expect("field");
    let horizontal = HorizontalAxis::new::<Dimensionless, One>("X", &x).expect("x");
    let vertical = VerticalAxis::new::<Dimensionless, One>("Y", &y).expect("y");
    let view =
        PlotView::heatmap_with_axes("slice", horizontal, vertical, field, SCALE).expect("view");
    let PlotKind::Heatmap {
        x: ax,
        y: ay,
        field: source,
        scale,
        ..
    } = view.kind()
    else {
        panic!("expected heatmap");
    };
    assert!(ptr::eq(ax.centers(), x.as_slice()));
    assert!(ptr::eq(ay.centers(), y.as_slice()));
    assert!(ptr::eq(source.as_slice(), values.as_slice()));
    assert_eq!(source.extents(), &[2, 3]);
    assert_eq!(scale.label, "Pressure");
    assert_eq!(
        view.scale_unit(),
        Some(<Pascal as LinearUnit<Pressure>>::SYMBOL)
    );
    let swapped = PlotView::heatmap_with_axes(
        "bad",
        HorizontalAxis::new::<Dimensionless, One>("X", &y).expect("x"),
        VerticalAxis::new::<Dimensionless, One>("Y", &x).expect("y"),
        field,
        SCALE,
    );
    assert!(matches!(swapped, Err(PlotDataError::ShapeMismatch)));
    assert!(HorizontalAxis::new::<Dimensionless, One>("X", &[1.0, 1.0, 3.0]).is_none());
}

#[test]
fn scatter_view_preserves_points_and_scalars_and_rejects_invalid_markers() {
    let points = [[0.0; 3], [1.0, 2.0, 3.0]];
    let values = [1.0, f64::NAN];
    let style = MarkerStyle::Scaled {
        values: &values,
        scale: SCALE.scale(),
        radius: 4,
    };
    let (x_name, y_name, z_name) = scatter_names();
    let view = PlotView::scatter_with_unit("points", x_name, y_name, z_name, &points, style)
        .expect("view");
    let PlotKind::Scatter {
        points: source,
        style,
        ..
    } = view.kind()
    else {
        panic!("expected scatter");
    };
    let MarkerStyle::Scaled {
        values: scalar,
        radius,
        ..
    } = style
    else {
        panic!("expected scaled markers");
    };
    assert!(ptr::eq(source, points.as_slice()));
    assert!(ptr::eq(scalar, values.as_slice()));
    assert_eq!(radius, 4);
    let (x_name, y_name, z_name) = scatter_names();
    assert!(matches!(
        PlotView::scatter_with_unit("bad", x_name, y_name, z_name, &points[..1], style),
        Err(PlotDataError::InvalidMarkers)
    ));
    let invalid = MarkerStyle::Solid {
        color: Rgba::new([1.0; 4]).expect("white"),
        radius: 0,
    };
    let (x_name, y_name, z_name) = scatter_names();
    assert!(matches!(
        PlotView::scatter_with_unit("bad", x_name, y_name, z_name, &points, invalid),
        Err(PlotDataError::InvalidMarkers)
    ));
}
