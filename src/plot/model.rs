//! Renderer-independent borrowed scientific plot model.

use core::fmt;

use crate::{
    color::{NamedColorMap, Rgba},
    view::{ScalarFieldView, SeriesView},
};

use super::PlotAxis;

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

/// An Iris color law and the physical quantity shown by its legend.
#[derive(Debug, Clone, Copy)]
pub struct ColorScale<'a> {
    /// Physical quantity and units.
    pub label: &'a str,
    /// Normalized Iris color law.
    pub map: NamedColorMap,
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
/// Neither a renderer nor an encoding format owns this data model. Physical
/// units are supplied by the caller at the display boundary; numerical
/// storage remains borrowed without conversion or copying.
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
        /// Horizontal and vertical axis labels.
        labels: [&'a str; 2],
        /// Borrowed series with paired coordinates and samples.
        series: &'a [SeriesView<'a, f64, f64>],
    },
    /// A row-major scalar field with validated display axes.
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

    /// Borrow paired line series with horizontal and vertical axis labels.
    #[must_use]
    pub const fn lines(
        title: &'a str,
        labels: [&'a str; 2],
        series: &'a [SeriesView<'a, f64, f64>],
    ) -> Self {
        Self {
            title,
            kind: PlotKind::Lines { labels, series },
        }
    }

    /// Borrow a row-major field with shape [vertical samples, horizontal samples].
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
        let x = PlotAxis::new(x).ok_or(PlotDataError::InvalidAxis)?;
        let y = PlotAxis::new(y).ok_or(PlotDataError::InvalidAxis)?;

        Ok(Self {
            title,
            kind: PlotKind::Heatmap {
                labels,
                x,
                y,
                field,
                scale,
            },
        })
    }

    /// Borrow three-dimensional points with optional scalar coloring.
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
        })
    }
}
