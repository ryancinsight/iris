use iris::{
    color::{ColorMap, Normalized},
    plot::{
        ColorScale, LineDomain, MarkerStyle, PlotAxis, PlotKind, PlotRange, PlotView, ScatterDomain,
    },
    view::SeriesView,
};
use serde::{Serialize, Serializer, ser::SerializeSeq};

#[derive(Serialize)]
pub(crate) struct PlotPayload<'a> {
    title: &'a str,
    #[serde(flatten)]
    data: Payload<'a>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Payload<'a> {
    Lines {
        labels: [&'a str; 2],
        units: [&'static str; 2],
        series: Series<'a>,
        x_bounds: [f64; 2],
        y_bounds: [f64; 2],
    },
    Heatmap {
        labels: [&'a str; 2],
        units: [&'static str; 2],
        x: &'a [f64],
        y: &'a [f64],
        x_edges: Edges<'a>,
        y_edges: Edges<'a>,
        values: &'a [f64],
        scale: Scale<'a>,
    },
    Scatter {
        labels: [&'a str; 3],
        units: [&'static str; 3],
        points: &'a [[f64; 3]],
        markers: Markers<'a>,
        bounds: [[f64; 2]; 3],
        relative_spans: [f64; 3],
    },
}

impl<'a> From<&PlotView<'a>> for PlotPayload<'a> {
    fn from(plot: &PlotView<'a>) -> Self {
        let units = plot.axis_units();
        let data = match plot.kind() {
            PlotKind::Lines { labels, series } => {
                let [x, y] = LineDomain::from_series(series).ranges();
                Payload::Lines {
                    labels,
                    units: [units[0], units[1]],
                    series: Series(series),
                    x_bounds: x.bounds(),
                    y_bounds: y.bounds(),
                }
            }
            PlotKind::Heatmap {
                labels,
                x,
                y,
                field,
                scale,
            } => Payload::Heatmap {
                labels,
                units: [units[0], units[1]],
                x: x.centers(),
                y: y.centers(),
                x_edges: Edges(x),
                y_edges: Edges(y),
                values: field.as_slice(),
                scale: Scale::new(scale, plot.scale_unit(), field.as_slice()),
            },
            PlotKind::Scatter {
                labels,
                points,
                style,
            } => {
                let domain = ScatterDomain::from_admitted_points(points)
                    .unwrap_or_else(|| ScatterDomain::from_ranges([PlotRange::unit(); 3]));
                Payload::Scatter {
                    labels,
                    units: [units[0], units[1], units[2]],
                    points,
                    markers: style.into(),
                    bounds: domain.bounds(),
                    relative_spans: domain.relative_spans(),
                }
            }
        };
        Self {
            title: plot.title(),
            data,
        }
    }
}

fn extent(values: impl IntoIterator<Item = f64>) -> PlotRange {
    PlotRange::from_values(values).unwrap_or_else(PlotRange::unit)
}

struct Edges<'a>(PlotAxis<'a>);

impl Serialize for Edges<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut sequence = serializer.serialize_seq(Some(self.0.centers().len() + 1))?;
        for edge in self.0.edges() {
            sequence.serialize_element(&edge)?;
        }
        sequence.end()
    }
}

struct Series<'a>(&'a [SeriesView<'a, f64, f64>]);

impl Serialize for Series<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Line<'a> {
            name: &'a str,
            x: &'a [f64],
            y: &'a [f64],
        }

        let mut sequence = serializer.serialize_seq(Some(self.0.len()))?;
        for view in self.0 {
            sequence.serialize_element(&Line {
                name: view.name(),
                x: view.coordinates(),
                y: view.samples(),
            })?;
        }
        sequence.end()
    }
}

#[derive(Serialize)]
struct Scale<'a> {
    label: &'a str,
    unit: Option<&'static str>,
    colors: Vec<[u8; 4]>,
    bounds: [f64; 2],
}

impl<'a> Scale<'a> {
    fn new(scale: ColorScale<'a>, unit: Option<&'static str>, values: &[f64]) -> Self {
        Self {
            label: scale.label,
            unit,
            bounds: extent(values.iter().copied()).bounds(),
            colors: (u8::MIN..=u8::MAX)
                .map(|channel| scale.map.sample(Normalized::from_u8(channel)).to_rgba8())
                .collect(),
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "style", rename_all = "snake_case")]
enum Markers<'a> {
    Solid {
        color: [u8; 4],
        radius: u8,
    },
    Scaled {
        values: &'a [f64],
        scale: Scale<'a>,
        radius: u8,
    },
}

impl<'a> From<MarkerStyle<'a>> for Markers<'a> {
    fn from(style: MarkerStyle<'a>) -> Self {
        match style {
            MarkerStyle::Solid { color, radius } => Self::Solid {
                color: color.to_rgba8(),
                radius,
            },
            MarkerStyle::Scaled {
                values,
                scale,
                radius,
            } => Self::Scaled {
                values,
                scale: Scale::new(scale, None, values),
                radius,
            },
        }
    }
}
