//! Value-level checks against the encoded browser data.

use aequitas::systems::si::{
    dimensions::{Dimensionless, Length, Pressure, Time},
    units::{Meter, One, Pascal, Second},
};
use aequitas::unit::LinearUnit;
use iris::{
    color::{ColorMap, NamedColorMap, Normalized, Rgba},
    plot::{
        AbscissaLabel, HorizontalAxis, OrdinateLabel, ScatterX, ScatterY, ScatterZ, VerticalAxis,
    },
    render::RenderBackend,
    view::{ScalarFieldView, SeriesView},
};
use iris_plot_html::{ColorScale, HtmlPlotBackend, MarkerStyle, Plot, PlotError};
use serde_json::{Value, json};
use tracing_subscriber::fmt::format::FmtSpan;

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_span_events(FmtSpan::FULL)
            .with_test_writer()
            .finish(),
    )
}

fn encoded(frame: &[u8]) -> (&str, Value) {
    let html = std::str::from_utf8(frame).expect("HTML document is UTF-8");
    let (_, encoded) = html.split_once("id=\"data\">").expect("data script");
    let (data, _) = encoded.split_once("</script>").expect("data script closes");
    (data.trim(), serde_json::from_str(data).expect("plot JSON"))
}

#[test]
fn lines_retain_samples_labels_and_track_missing_values() {
    let _trace = trace();
    let samples = tracing::info_span!("arrange").in_scope(|| [2.0, f64::NAN, -3.0]);
    let name = "A </script><script>unexpected</script>";
    let views = [SeriesView::new(name, &[0.5, 1.0, 2.0], &samples).expect("paired series")];
    let plot = Plot::lines_with_units(
        name,
        AbscissaLabel::<Second>::new("Time"),
        OrdinateLabel::<Pascal>::new::<Pressure>("Pressure"),
        &views,
    );
    let mut renderer = HtmlPlotBackend::default();

    let (data, parsed) = tracing::info_span!("act")
        .in_scope(|| encoded(renderer.render(&plot).expect("standalone HTML")));
    let _assert = tracing::info_span!("assert").entered();
    assert!(!data.contains('<'));
    assert_eq!(
        parsed,
        json!({
            "kind": "lines",
            "title": name,
            "labels": ["Time", "Pressure"],
            "units": [
                <Second as LinearUnit<Time>>::SYMBOL,
                <Pascal as LinearUnit<Pressure>>::SYMBOL,
            ],
            "x_bounds": [0.5, 2.0],
            "y_bounds": [-3.0, 2.0],
            "series": [{"name": name, "x": [0.5, 1.0, 2.0], "y": [2.0, null, -3.0]}]
        })
    );
}

#[test]
fn heatmap_uses_row_major_values_and_the_iris_palette() {
    let _trace = trace();
    let (x, y, values) = tracing::info_span!("arrange").in_scope(|| {
        (
            [1.0, 2.5],
            [-3.0, -2.0, 5.0],
            [1.0, 2.0, 4.0, 7.0, 11.0, 16.0],
        )
    });
    let field = ScalarFieldView::new(&values, [3, 2]).expect("valid field");
    let scale = ColorScale::of::<Pressure, Pascal>("Pressure", NamedColorMap::Viridis);
    let mut renderer = HtmlPlotBackend::default();
    let (parsed, shape_failure, axis_failure) = tracing::info_span!("act").in_scope(|| {
        let plot = Plot::heatmap_with_axes(
            "slice",
            HorizontalAxis::new::<Length, Meter>("X", &x).expect("x"),
            VerticalAxis::new::<Length, Meter>("Y", &y).expect("y"),
            field,
            scale,
        )
        .expect("valid axes");
        let (_, parsed) = encoded(renderer.render(&plot).expect("rendered plot"));
        (
            parsed,
            Plot::heatmap_with_axes(
                "slice",
                HorizontalAxis::new::<Length, Meter>("X", &y).expect("x"),
                VerticalAxis::new::<Length, Meter>("Y", &x).expect("y"),
                field,
                scale,
            ),
            HorizontalAxis::new::<Length, Meter>("X", &[2.0, 1.0]),
        )
    });
    let _assert = tracing::info_span!("assert").entered();
    assert_eq!(parsed["kind"], json!("heatmap"));
    assert_eq!(parsed["x"], json!(x));
    assert_eq!(parsed["y"], json!(y));
    assert_eq!(parsed["x_edges"], json!([0.25, 1.75, 3.25]));
    assert_eq!(parsed["y_edges"], json!([-3.5, -2.5, 1.5, 8.5]));
    assert_eq!(parsed["values"], json!(values));
    assert_eq!(parsed["scale"]["label"], json!("Pressure"));
    assert_eq!(
        parsed["scale"]["unit"],
        json!(<Pascal as LinearUnit<Pressure>>::SYMBOL)
    );
    assert_eq!(parsed["scale"]["bounds"], json!([1.0, 16.0]));
    for channel in [0, 137, 255] {
        let expected = scale.map.sample(Normalized::from_u8(channel)).to_rgba8();
        assert_eq!(
            parsed["scale"]["colors"][usize::from(channel)],
            json!(expected)
        );
    }
    assert!(matches!(shape_failure, Err(PlotError::ShapeMismatch)));
    assert!(axis_failure.is_none());
}

#[test]
fn scatter_data_and_color_values_are_preserved_on_frame_reuse() {
    let _trace = trace();
    let points = tracing::info_span!("arrange").in_scope(|| [[0.0, 0.5, -1.0], [5.0, -0.75, 0.0]]);
    let style = MarkerStyle::Scaled {
        values: &[4.0, -1.0],
        scale: ColorScale::unitless("Scalar", NamedColorMap::CoolWarm),
        radius: 3,
    };
    let mut renderer = HtmlPlotBackend::default();
    let (first, second, missing_value) = tracing::info_span!("act").in_scope(|| {
        let colored = Plot::scatter_with_unit(
            "colored",
            ScatterX::<One>::new::<Dimensionless>("x"),
            ScatterY::<One>::new::<Dimensionless>("y"),
            ScatterZ::<One>::new::<Dimensionless>("z"),
            &points,
            style,
        )
        .expect("valid markers");
        let first = encoded(renderer.render(&colored).expect("colored plot")).1;
        let solid = MarkerStyle::Solid {
            color: Rgba::new([1.0, 0.0, 0.0, 1.0]).expect("red"),
            radius: 4,
        };
        let plain = Plot::scatter_with_unit(
            "plain",
            ScatterX::<One>::new::<Dimensionless>("x"),
            ScatterY::<One>::new::<Dimensionless>("y"),
            ScatterZ::<One>::new::<Dimensionless>("z"),
            &points,
            solid,
        )
        .expect("valid markers");
        let second = encoded(renderer.render(&plain).expect("plain plot")).1;
        let missing = Plot::scatter_with_unit(
            "bad",
            ScatterX::<One>::new::<Dimensionless>("x"),
            ScatterY::<One>::new::<Dimensionless>("y"),
            ScatterZ::<One>::new::<Dimensionless>("z"),
            &points[..1],
            style,
        );
        (first, second, missing)
    });
    let _assert = tracing::info_span!("assert").entered();
    assert_eq!(first["points"], json!(points));
    assert_eq!(
        first["bounds"],
        json!([[0.0, 5.0], [-0.75, 0.5], [-1.0, 0.0]])
    );
    assert_eq!(first["relative_spans"], json!([1.0, 0.25, 0.2]));
    assert_eq!(first["markers"]["scale"]["bounds"], json!([-1.0, 4.0]));
    assert_eq!(first["markers"]["values"], json!([4.0, -1.0]));
    assert_eq!(second["title"], json!("plain"));
    assert_eq!(
        second["markers"],
        json!({"style":"solid","color":[255,0,0,255],"radius":4})
    );
    assert!(matches!(missing_value, Err(PlotError::InvalidMarkers)));
}

#[test]
fn corrected_viridis_browser_pixels_match_reference() {
    let values = [0.0, 1.0, 2.0, 3.0];
    let field = ScalarFieldView::new(&values, [2, 2]).expect("field");
    let axis = [0.0, 1.0];
    let scale = ColorScale::of::<Pressure, Pascal>("Pressure", NamedColorMap::Viridis);
    let plot = Plot::heatmap_with_axes(
        "reference",
        HorizontalAxis::new::<Length, Meter>("X", &axis).expect("x"),
        VerticalAxis::new::<Length, Meter>("Y", &axis).expect("y"),
        field,
        scale,
    )
    .expect("valid axes");
    let mut renderer = HtmlPlotBackend::default();
    let (_, parsed) = encoded(renderer.render(&plot).expect("HTML"));
    for (index, expected) in [
        (0_usize, [68, 1, 84, 255]),
        (64, [58, 82, 139, 255]),
        (128, [32, 145, 140, 255]),
        (192, [96, 202, 97, 255]),
        (255, [253, 231, 37, 255]),
    ] {
        assert_eq!(parsed["scale"]["colors"][index], json!(expected));
    }
}

#[test]
fn core_plot_view_and_compatibility_facade_render_identical_documents() {
    use iris::plot::PlotView;

    let x = [0.0, 1.0];
    let values = [0.0, 0.5, f64::NAN, 1.0];
    let field = ScalarFieldView::new(&values, [2, 2]).expect("field");
    let scale = ColorScale::of::<Pressure, Pascal>("Pressure", NamedColorMap::Viridis);
    let core = PlotView::heatmap_with_axes(
        "shared",
        HorizontalAxis::new::<Length, Meter>("X", &x).expect("x"),
        VerticalAxis::new::<Length, Meter>("Y", &x).expect("y"),
        field,
        scale,
    )
    .expect("core view");
    let legacy = Plot::heatmap_with_axes(
        "shared",
        HorizontalAxis::new::<Length, Meter>("X", &x).expect("x"),
        VerticalAxis::new::<Length, Meter>("Y", &x).expect("y"),
        field,
        scale,
    )
    .expect("facade");
    let mut backend = HtmlPlotBackend::default();
    let expected = backend.render(&core).expect("shared rendering").to_vec();
    assert_eq!(backend.render(&legacy).expect("facade rendering"), expected);
    let converted = Plot::from(core);
    assert_eq!(
        backend.render(&converted).expect("converted view"),
        expected
    );
}

#[test]
fn heatmap_encodes_the_corrected_adjacent_center_boundary() {
    let x = [0.0, 1.0, 1.0_f64.next_up(), 2.0];
    let y = [0.0];
    let values = [0.0, 0.25, 0.75, 1.0];
    let field = ScalarFieldView::new(&values, [1, 4]).expect("field");
    let plot = Plot::heatmap_with_axes(
        "adjacent centers",
        HorizontalAxis::new::<Dimensionless, One>("x", &x).expect("x"),
        VerticalAxis::new::<Dimensionless, One>("y", &y).expect("y"),
        field,
        ColorScale::unitless("value", NamedColorMap::Grayscale),
    )
    .expect("heatmap");
    let mut renderer = HtmlPlotBackend::default();
    let (_, parsed) = encoded(renderer.render(&plot).expect("HTML"));
    assert_eq!(parsed["x"], json!(x));
    assert_eq!(parsed["x_edges"], json!([-0.5, 0.5, x[2], 1.5, 2.5]));
    assert_eq!(parsed["values"], json!(values));
}
