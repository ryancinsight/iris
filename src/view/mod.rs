//! Zero-copy domain-result views.
//!
//! Physical axes use an aequitas linear unit. Sample storage stays a borrowed
//! slice; unit conversion happens when a caller reads an axis unit.

mod axis;
mod geometry;
mod readout;
mod scalar_field;
mod series;

pub use axis::{Abscissa, Axis, Ordinate, Unitless};
pub use geometry::{FieldGeometry, FieldOrigin, SampleSpacing};
pub use readout::{InAxisUnit, write_in_axis_unit};
pub use scalar_field::{PositionedField, ScalarField, ScalarFieldView};
pub use series::{LabeledSeries, SeriesView};
