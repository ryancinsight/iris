//! Allocation-free binary numeric transport for validated Iris plot views.
//!
//! Iris owns scientific model validation; Consus owns endian conversion and
//! parse budgets. This adapter owns only the versioned plot transport envelope.
//! Labels and color policy remain separate from the binary numeric payload.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod envelope;
mod error;
mod heatmap;
mod lines;
mod scatter;

pub use error::WireError;
pub use heatmap::{HeatmapEncoder, HeatmapPacket};
pub use lines::{DecodedLines, LineEncoder, LinePacket};
pub use scatter::{ScatterEncoder, ScatterPacket, ScatterStyle};
