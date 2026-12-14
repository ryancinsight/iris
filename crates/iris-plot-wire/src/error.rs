//! Failures at the plot wire boundary.

use core::fmt;

use iris::plot::PlotDataError;

/// Failure at the scientific plot numeric transport boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireError {
    /// The source model is not a heatmap.
    NotHeatmap,
    /// The source model is not a line plot.
    NotLines,
    /// The source model is not a scatter plot.
    NotScatter,
    /// Scalar-color metadata does not match the numeric packet.
    StyleMismatch,
    /// Magic, version, or shape fields are invalid.
    InvalidHeader,
    /// The declared shape or byte length cannot be represented.
    SizeOverflow,
    /// The declared numeric payload exceeds the Consus parse budget.
    BudgetExceeded,
    /// The encoded input or caller's output storage has the wrong length.
    LengthMismatch {
        /// Required length in the units of the relevant buffer.
        expected: usize,
        /// Actual length in the same units.
        actual: usize,
    },
    /// Decoded display axes or field cannot form a validated Iris plot.
    InvalidPlot(PlotDataError),
}

impl fmt::Display for WireError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotHeatmap => formatter.write_str("expected heatmap"),
            Self::NotLines => formatter.write_str("expected line plot"),
            Self::NotScatter => formatter.write_str("expected scatter plot"),
            Self::StyleMismatch => {
                formatter.write_str("scatter color metadata differs from packet")
            }
            Self::InvalidHeader => formatter.write_str("invalid plot wire header"),
            Self::SizeOverflow => formatter.write_str("plot wire size overflow"),
            Self::BudgetExceeded => formatter.write_str("plot wire exceeds parse budget"),
            Self::LengthMismatch { expected, actual } => {
                write!(formatter, "expected length {expected}, received {actual}")
            }
            Self::InvalidPlot(error) => error.fmt(formatter),
        }
    }
}

impl core::error::Error for WireError {}
