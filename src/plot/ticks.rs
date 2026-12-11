//! Allocation-free numerical ticks for scientific plot axes.

use super::{PlotRange, PlotViewport};

/// Which plot coordinate a tick labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlotDimension {
    /// Horizontal axis in bottom-left normalized plot coordinates.
    Horizontal,
    /// Vertical axis in bottom-left normalized plot coordinates.
    Vertical,
}

/// A visible tick location and its optional physical-coordinate label value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlotTick {
    /// Position along the viewport axis, from zero to one inclusive.
    pub position: f64,
    /// Value in the caller's display units, or absent if unrepresentable.
    pub value: Option<f64>,
}

/// Stream equally spaced viewport ticks, including both ends.
///
/// Values follow the inverse plot transform, including coordinates outside
/// the original data range when panned or zoomed out. Unrepresentable labels
/// remain absent instead of becoming infinity. Formatting, collision
/// avoidance, and text rasterization belong to the renderer.
///
/// Returns `None` if fewer than two ticks are requested. The iterator does not
/// allocate or collect the coordinates.
#[must_use]
pub fn plot_ticks(
    range: PlotRange,
    view: PlotViewport,
    dimension: PlotDimension,
    count: u32,
) -> Option<impl ExactSizeIterator<Item = PlotTick>> {
    let denominator = f64::from(count.checked_sub(1)?);
    if count < 2 {
        return None;
    }
    Some((0..count).map(move |index| {
        let position = f64::from(index) / denominator;
        let fraction = match dimension {
            PlotDimension::Horizontal => view.to_plot([position, 0.0]).map(|point| point[0]),
            PlotDimension::Vertical => view.to_plot([0.0, position]).map(|point| point[1]),
        };
        PlotTick {
            position,
            value: fraction.and_then(|coordinate| range.coordinate_at(coordinate)),
        }
    }))
}
