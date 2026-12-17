//! Renderer-independent borrowed scientific plot model.

use core::fmt;

use aequitas::unit::LinearUnit;

use crate::{
    color::{NamedColorMap, Rgba},
    view::{ScalarFieldView, SeriesView},
};

use super::roles::{AbscissaLabel, OrdinateLabel, ScatterX, ScatterY, ScatterZ};
use super::{HorizontalAxis, VerticalAxis};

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
/// The unit abbreviation comes from [`aequitas::unit::LinearUnit::SYMBOL`] or is absent.
/// It is not a second free string next to the quantity name.
#[derive(Debug, Clone, Copy)]
pub struct ColorScale<'a> {
    /// Quantity name, without a unit abbreviation.
    pub label: &'a str,
    /// Normalized Iris color law.
    pub map: NamedColorMap,
    unit: Option<&'static str>,
}

impl<'a> ColorScale<'a> {
    /// Legend for a quantity that has no physical unit.
    #[must_use]
    pub const fn unitless(label: &'a str, map: NamedColorMap) -> Self {
        Self {
            label,
            map,
            unit: None,
        }
    }

    /// Legend whose unit abbreviation is `U::SYMBOL`.
    #[must_use]
    pub const fn of<D, U>(label: &'a str, map: NamedColorMap) -> Self
    where
        U: LinearUnit<D>,
    {
        Self {
            label,
            map,
            unit: Some(<U as LinearUnit<D>>::SYMBOL),
        }
    }

    /// Unit abbreviation, when the scale was built from an aequitas unit.
    #[must_use]
    pub const fn unit(self) -> Option<&'static str> {
        self.unit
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
}

/// Read-only description of an admitted plot's borrowed data.
///
/// Rendering consumers obtain this from a validated [`PlotView`].
#[derive(Debug, Clone, Copy)]
pub enum PlotKind<'a> {
    /// Paired line series.
    Lines {
        /// Horizontal and vertical quantity names.
        labels: [&'a str; 2],
        /// Unit abbreviations from aequitas, parallel to `labels`.
        units: [&'static str; 2],
        /// Borrowed series with paired coordinates and samples.
        series: &'a [SeriesView<'a, f64, f64>],
    },
    /// A row-major scalar field with validated display axes.
    ///
    /// Shape is `[vertical, horizontal]`. That is C order on
    /// [`ScalarFieldView`]: the horizontal extent varies fastest.
    Heatmap {
        /// Horizontal and vertical quantity names.
        labels: [&'a str; 2],
        /// Unit abbreviations from aequitas, parallel to `labels`.
        units: [&'static str; 2],
        /// Horizontal display axis.
        x: HorizontalAxis<'a>,
        /// Vertical display axis.
        y: VerticalAxis<'a>,
        /// Source field in vertical, horizontal shape order.
        field: ScalarFieldView<'a, f64, 2>,
        /// Scientific color law and legend label.
        scale: ColorScale<'a>,
    },
    /// Three-dimensional point coordinates of one shared dimension.
    Scatter {
        /// Coordinate names in x, y, z order.
        labels: [&'a str; 3],
        /// One shared unit abbreviation, repeated for each axis.
        units: [&'static str; 3],
        /// Borrowed source points, already expressed in `units`' unit.
        points: &'a [[f64; 3]],
        /// Solid or scalar-colored marker policy.
        style: MarkerStyle<'a>,
    },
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

    /// Borrow paired line series whose display numbers are in the named units.
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::units::{Pascal, Second};
    /// use iris::plot::{AbscissaLabel, OrdinateLabel, PlotView};
    /// use iris::view::SeriesView;
    /// let series = [SeriesView::new("p", &[0.0_f64], &[1.0]).unwrap()];
    /// let x = AbscissaLabel::<Second>::new("Time");
    /// let y = OrdinateLabel::<Pascal>::new::<aequitas::systems::si::dimensions::Pressure>("Pressure");
    /// let _ = PlotView::lines("t", y, x, &series);
    /// ```
    #[must_use]
    pub const fn lines<Ux, Uy>(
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
                units: [abscissa_unit, ordinate_unit],
                series,
            },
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
    /// let horizontal = HorizontalAxis::new::<Meter>("x", &centers).unwrap();
    /// let vertical = VerticalAxis::new::<Meter>("y", &centers).unwrap();
    /// let _ = PlotView::heatmap("t", vertical, horizontal, field, scale);
    /// ```
    pub fn heatmap(
        title: &'a str,
        horizontal: HorizontalAxis<'a>,
        vertical: VerticalAxis<'a>,
        field: ScalarFieldView<'a, f64, 2>,
        scale: ColorScale<'a>,
    ) -> Result<Self, PlotDataError> {
        if field.extents() != &[vertical.centers().len(), horizontal.centers().len()] {
            return Err(PlotDataError::ShapeMismatch);
        }

        Ok(Self {
            title,
            kind: PlotKind::Heatmap {
                labels: [horizontal.label(), vertical.label()],
                units: [horizontal.symbol(), vertical.symbol()],
                x: horizontal,
                y: vertical,
                field,
                scale,
            },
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
    /// let _ = PlotView::scatter(
    ///     "t",
    ///     ScatterX::<Meter>::new("x"),
    ///     ScatterY::<Pascal>::new::<aequitas::systems::si::dimensions::Pressure>("y"),
    ///     ScatterZ::<Meter>::new("z"),
    ///     &[[0.0, 0.0, 0.0]],
    ///     style,
    /// );
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error for a zero marker radius or mismatched scalar data.
    pub fn scatter<U>(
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
                units: [x_unit, y_unit, z_unit],
                points,
                style,
            },
        })
    }
}
