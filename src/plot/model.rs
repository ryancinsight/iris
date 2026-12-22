//! Renderer-independent borrowed scientific plot model.

use core::fmt;

use aequitas::unit::LinearUnit;

use crate::{
    color::{NamedColorMap, Rgba},
    view::{ScalarFieldView, SeriesView},
};

use super::roles::{AbscissaLabel, OrdinateLabel, ScatterX, ScatterY, ScatterZ};
use super::{HorizontalAxis, PlotAxis, VerticalAxis};

/// Failure to admit scientific data into a renderer-independent plot view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlotDataError {
    /// The heatmap axes and scalar-field extents differ.
    ShapeMismatch,
    /// An axis is empty, nonfinite, nonincreasing or has collapsed display boundaries.
    InvalidAxis,
    /// The marker radius is zero or a scaled marker is missing scalar values.
    InvalidMarkers,
}

impl fmt::Display for PlotDataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShapeMismatch => formatter.write_str("heatmap axes do not match the field"),
            Self::InvalidAxis => {
                formatter.write_str("heatmap axes must have finite increasing boundaries")
            }
            Self::InvalidMarkers => formatter.write_str("invalid scatter marker radius or values"),
        }
    }
}

impl core::error::Error for PlotDataError {}

/// An Iris color law and the quantity shown by its legend.
///
/// These two fields are the published constructor. [`Self::of`] records
/// `U::SYMBOL` on [`MeasuredColorScale`] instead of a second free string.
#[derive(Debug, Clone, Copy)]
pub struct ColorScale<'a> {
    /// Quantity name.
    pub label: &'a str,
    /// Normalized Iris color law.
    pub map: NamedColorMap,
}

impl<'a> ColorScale<'a> {
    /// Legend for a quantity that has no physical unit.
    #[must_use]
    pub const fn unitless(label: &'a str, map: NamedColorMap) -> Self {
        Self { label, map }
    }

    /// Legend whose unit abbreviation is `U::SYMBOL`.
    #[must_use]
    pub const fn of<D, U>(label: &'a str, map: NamedColorMap) -> MeasuredColorScale<'a>
    where
        U: LinearUnit<D>,
    {
        MeasuredColorScale {
            label,
            map,
            unit: <U as LinearUnit<D>>::SYMBOL,
        }
    }
}

/// Color legend that records an aequitas unit abbreviation beside the name.
#[derive(Debug, Clone, Copy)]
pub struct MeasuredColorScale<'a> {
    /// Quantity name, without a unit abbreviation.
    pub label: &'a str,
    /// Normalized Iris color law.
    pub map: NamedColorMap,
    unit: &'static str,
}

impl<'a> MeasuredColorScale<'a> {
    /// Abbreviation captured from `U::SYMBOL`.
    #[must_use]
    pub const fn unit(self) -> &'static str {
        self.unit
    }

    /// The published scale, without the abbreviation.
    #[must_use]
    pub const fn scale(self) -> ColorScale<'a> {
        ColorScale {
            label: self.label,
            map: self.map,
        }
    }
}

/// Color legend accepted by [`PlotView::heatmap_with_axes`].
pub trait ColorLegend<'a> {
    /// Split the borrowed scale from its optional unit abbreviation.
    fn legend(self) -> (ColorScale<'a>, Option<&'static str>);
}

impl<'a> ColorLegend<'a> for ColorScale<'a> {
    fn legend(self) -> (ColorScale<'a>, Option<&'static str>) {
        (self, None)
    }
}

impl<'a> ColorLegend<'a> for MeasuredColorScale<'a> {
    fn legend(self) -> (ColorScale<'a>, Option<&'static str>) {
        (self.scale(), Some(self.unit))
    }
}

/// Solid or value-scaled coloring for a spatial point cloud.
#[derive(Debug, Clone, Copy)]
pub enum MarkerStyle<'a> {
    /// Draw one color at every point.
    Solid {
        /// Normalized display color.
        color: Rgba,
        /// Marker radius in display pixels.
        radius: u8,
    },
    /// Compute the marker color from a scalar at each point.
    Scaled {
        /// One value per point.
        values: &'a [f64],
        /// Color law and caption.
        scale: ColorScale<'a>,
        /// Marker radius in display pixels.
        radius: u8,
    },
}

/// A validated scientific plot borrowing its labels and binary64 data.
///
/// Neither a renderer nor an encoding format owns this data model. Display
/// numbers stay borrowed `f64` values already expressed in the axis unit.
/// The unit abbreviation is `U::SYMBOL`, captured when the axis is built.
/// Numerical kernels do not convert per sample.
#[derive(Debug, Clone, Copy)]
pub struct PlotView<'a> {
    title: &'a str,
    kind: PlotKind<'a>,
    axis_units: RecordedUnits,
    scale_unit: Option<&'static str>,
}

/// Read-only description of an admitted plot's borrowed data.
///
/// Rendering consumers obtain this from a validated [`PlotView`].
#[derive(Debug, Clone, Copy)]
pub enum PlotKind<'a> {
    /// Paired line series.
    Lines {
        /// Horizontal and vertical axis labels.
        labels: [&'a str; 2],
        /// Borrowed series with paired coordinates and samples.
        series: &'a [SeriesView<'a, f64, f64>],
    },
    /// A row-major scalar field with validated display axes.
    ///
    /// Shape is `[vertical, horizontal]`. That is C order on
    /// [`ScalarFieldView`]: the horizontal extent varies fastest.
    Heatmap {
        /// Horizontal and vertical axis labels.
        labels: [&'a str; 2],
        /// Horizontal display axis.
        x: PlotAxis<'a>,
        /// Vertical display axis.
        y: PlotAxis<'a>,
        /// Source field in vertical, horizontal shape order.
        field: ScalarFieldView<'a, f64, 2>,
        /// Scientific color law and legend label.
        scale: ColorScale<'a>,
    },
    /// Three-dimensional point coordinates.
    Scatter {
        /// Coordinate labels in x, y, z order.
        labels: [&'a str; 3],
        /// Borrowed source points.
        points: &'a [[f64; 3]],
        /// Solid or scalar-colored marker policy.
        style: MarkerStyle<'a>,
    },
}

/// Unit abbreviations recorded beside a [`PlotView`], outside [`PlotKind`].
///
/// [`PlotKind`] keeps the published fields. Abbreviations from aequitas live
/// here so a match on the published variants does not change.
#[derive(Debug, Clone, Copy)]
enum RecordedUnits {
    /// The published constructors do not name an aequitas unit.
    Absent,
    /// Horizontal and vertical abbreviations.
    Pair([&'static str; 2]),
    /// x, y, and z abbreviations. A scatter domain uses one shared unit.
    Triple([&'static str; 3]),
}

impl<'a> PlotView<'a> {
    /// Borrow the title without allocating.
    #[must_use]
    pub const fn title(self) -> &'a str {
        self.title
    }

    /// Borrow the validated plot description without copying numeric data.
    #[must_use]
    pub const fn kind(self) -> PlotKind<'a> {
        self.kind
    }

    /// Unit abbreviations parallel to the axis labels.
    ///
    /// Lines and heatmaps use the first two entries. Scatter uses all three.
    /// The published constructors return empty strings. The color-legend
    /// abbreviation is [`Self::scale_unit`].
    #[must_use]
    pub const fn axis_units(self) -> [&'static str; 3] {
        match self.axis_units {
            RecordedUnits::Absent => ["", "", ""],
            RecordedUnits::Pair([horizontal, vertical]) => [horizontal, vertical, ""],
            RecordedUnits::Triple(units) => units,
        }
    }

    /// Color-legend abbreviation, when the scale was built from an aequitas unit.
    #[must_use]
    pub const fn scale_unit(self) -> Option<&'static str> {
        self.scale_unit
    }

    /// Borrow paired line series whose display numbers are in the named units.
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::units::{Pascal, Second};
    /// use iris::plot::{AbscissaLabel, OrdinateLabel, PlotView};
    /// use iris::view::SeriesView;
    /// let series = [SeriesView::new("p", &[0.0_f64], &[1.0]).unwrap()];
    /// let x = AbscissaLabel::<Second>::new("Time");
    /// let y = OrdinateLabel::<Pascal>::new::<aequitas::systems::si::dimensions::Pressure>("Pressure");
    /// let _ = PlotView::lines_with_units("t", y, x, &series);
    /// ```
    #[must_use]
    pub const fn lines_with_units<Ux, Uy>(
        title: &'a str,
        abscissa: AbscissaLabel<'a, Ux>,
        ordinate: OrdinateLabel<'a, Uy>,
        series: &'a [SeriesView<'a, f64, f64>],
    ) -> Self {
        let (abscissa_label, abscissa_unit) = abscissa.into_parts();
        let (ordinate_label, ordinate_unit) = ordinate.into_parts();
        Self {
            title,
            kind: PlotKind::Lines {
                labels: [abscissa_label, ordinate_label],
                series,
            },
            axis_units: RecordedUnits::Pair([abscissa_unit, ordinate_unit]),
            scale_unit: None,
        }
    }

    /// Borrow a row-major field with shape `[vertical, horizontal]`.
    ///
    /// The horizontal extent varies fastest. [`ScalarFieldView::value_at`]
    /// reads the same address as `[row, column]`.
    ///
    /// # Errors
    ///
    /// Returns an error when the field extents differ from the axes. Axis
    /// validation happens in [`HorizontalAxis::new`] and [`VerticalAxis::new`].
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::units::Meter;
    /// use iris::color::NamedColorMap;
    /// use iris::plot::{ColorScale, HorizontalAxis, PlotView, VerticalAxis};
    /// use iris::view::ScalarFieldView;
    /// let centers = [0.0_f64, 1.0];
    /// let field = ScalarFieldView::new(&[0.0, 1.0, 2.0, 3.0], [2, 2]).unwrap();
    /// let scale = ColorScale::unitless("v", NamedColorMap::Viridis);
    /// let horizontal = HorizontalAxis::new::<aequitas::systems::si::dimensions::Length, Meter>("x", &centers).unwrap();
    /// let vertical = VerticalAxis::new::<aequitas::systems::si::dimensions::Length, Meter>("y", &centers).unwrap();
    /// let _ = PlotView::heatmap_with_axes("t", vertical, horizontal, field, scale);
    /// ```
    pub fn heatmap_with_axes<L: ColorLegend<'a>>(
        title: &'a str,
        horizontal: HorizontalAxis<'a>,
        vertical: VerticalAxis<'a>,
        field: ScalarFieldView<'a, f64, 2>,
        scale: L,
    ) -> Result<Self, PlotDataError> {
        if field.extents() != &[vertical.centers().len(), horizontal.centers().len()] {
            return Err(PlotDataError::ShapeMismatch);
        }
        let (scale, scale_unit) = scale.legend();

        Ok(Self {
            title,
            kind: PlotKind::Heatmap {
                labels: [horizontal.label(), vertical.label()],
                x: horizontal.axis(),
                y: vertical.axis(),
                field,
                scale,
            },
            axis_units: RecordedUnits::Pair([horizontal.symbol(), vertical.symbol()]),
            scale_unit,
        })
    }

    /// Borrow three-dimensional points that share one aequitas dimension.
    ///
    /// Aspect preservation compares the three spans. A point whose components
    /// have different dimensions cannot be passed: `x`, `y` and `z` share `U`.
    /// Display coordinates are already expressed in `U`.
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::units::{Meter, Pascal};
    /// use iris::plot::{MarkerStyle, PlotView, ScatterX, ScatterY, ScatterZ};
    /// use iris::color::Rgba;
    /// let style = MarkerStyle::Solid { color: Rgba::new([0.0, 0.0, 0.0, 1.0]).unwrap(), radius: 2 };
    /// let _ = PlotView::scatter_with_unit(
    ///     "t",
    ///     ScatterX::<Meter>::new::<aequitas::systems::si::dimensions::Length>("x"),
    ///     ScatterY::<Pascal>::new::<aequitas::systems::si::dimensions::Pressure>("y"),
    ///     ScatterZ::<Meter>::new::<aequitas::systems::si::dimensions::Length>("z"),
    ///     &[[0.0, 0.0, 0.0]],
    ///     style,
    /// );
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error for a zero marker radius or mismatched scalar data.
    pub fn scatter_with_unit<U>(
        title: &'a str,
        x: ScatterX<'a, U>,
        y: ScatterY<'a, U>,
        z: ScatterZ<'a, U>,
        points: &'a [[f64; 3]],
        style: MarkerStyle<'a>,
    ) -> Result<Self, PlotDataError> {
        let valid = match style {
            MarkerStyle::Solid { radius, .. } => radius > 0,
            MarkerStyle::Scaled { radius, values, .. } => {
                radius > 0 && values.len() == points.len()
            }
        };
        if !valid {
            return Err(PlotDataError::InvalidMarkers);
        }

        let (x_label, x_unit) = x.into_parts();
        let (y_label, y_unit) = y.into_parts();
        let (z_label, z_unit) = z.into_parts();
        Ok(Self {
            title,
            kind: PlotKind::Scatter {
                labels: [x_label, y_label, z_label],
                points,
                style,
            },
            axis_units: RecordedUnits::Triple([x_unit, y_unit, z_unit]),
            scale_unit: None,
        })
    }

    /// Borrow paired line series with horizontal and vertical axis labels.
    ///
    /// This is the published constructor. [`Self::lines_with_units`] records
    /// the aequitas abbreviations beside those labels.
    #[must_use]
    pub const fn lines(
        title: &'a str,
        labels: [&'a str; 2],
        series: &'a [SeriesView<'a, f64, f64>],
    ) -> Self {
        Self {
            title,
            kind: PlotKind::Lines { labels, series },
            axis_units: RecordedUnits::Absent,
            scale_unit: None,
        }
    }

    /// Borrow a row-major field with shape `[vertical samples, horizontal samples]`.
    ///
    /// This is the published constructor. [`Self::heatmap_with_axes`] names each
    /// axis with an aequitas unit. The free-string labels stay on this path so
    /// the packaged wire crate can keep resolving published Iris.
    ///
    /// # Errors
    ///
    /// Returns an error for malformed axes or a field with different extents.
    pub fn heatmap(
        title: &'a str,
        labels: [&'a str; 2],
        x: &'a [f64],
        y: &'a [f64],
        field: ScalarFieldView<'a, f64, 2>,
        scale: ColorScale<'a>,
    ) -> Result<Self, PlotDataError> {
        if field.extents() != &[y.len(), x.len()] {
            return Err(PlotDataError::ShapeMismatch);
        }
        let x = HorizontalAxis::from_display(labels[0], x).ok_or(PlotDataError::InvalidAxis)?;
        let y = VerticalAxis::from_display(labels[1], y).ok_or(PlotDataError::InvalidAxis)?;
        Ok(Self {
            title,
            kind: PlotKind::Heatmap {
                labels,
                x: x.axis(),
                y: y.axis(),
                field,
                scale,
            },
            axis_units: RecordedUnits::Absent,
            scale_unit: None,
        })
    }

    /// Borrow three-dimensional points with optional scalar coloring.
    ///
    /// This is the published constructor. [`Self::scatter_with_unit`] requires
    /// one shared aequitas unit for all three axes.
    ///
    /// # Errors
    ///
    /// Returns an error for a zero marker radius or mismatched scalar data.
    pub fn scatter(
        title: &'a str,
        labels: [&'a str; 3],
        points: &'a [[f64; 3]],
        style: MarkerStyle<'a>,
    ) -> Result<Self, PlotDataError> {
        let valid = match style {
            MarkerStyle::Solid { radius, .. } => radius > 0,
            MarkerStyle::Scaled { radius, values, .. } => {
                radius > 0 && values.len() == points.len()
            }
        };
        if !valid {
            return Err(PlotDataError::InvalidMarkers);
        }
        Ok(Self {
            title,
            kind: PlotKind::Scatter {
                labels,
                points,
                style,
            },
            axis_units: RecordedUnits::Absent,
            scale_unit: None,
        })
    }
}
