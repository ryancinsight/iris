//! Plot constructors and the browser payload encoding.

pub use iris::plot::{ColorScale, MarkerStyle};

mod encoding;
mod facade;
pub(crate) use encoding::PlotPayload;
pub use facade::Plot;
