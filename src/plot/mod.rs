//! Plot geometry and finite scalar domains shared by native and browser adapters.

mod axis;
mod camera;
mod heatmap;
mod lines;
mod model;
mod range;
mod scatter;
mod scatter_scene;
mod ticks;
mod viewport;
pub use axis::PlotAxis;
pub use camera::{ProjectedMarker, ScatterCamera, frontmost_marker};
pub use heatmap::{Heatmap, HeatmapSample};
pub use lines::{LineDomain, LineHit, LineSegment};
pub use model::{ColorScale, MarkerStyle, PlotDataError, PlotKind, PlotView};
pub use range::PlotRange;
pub use scatter::ScatterDomain;
pub use scatter_scene::{ColoredMarker, ScatterScene};
pub use ticks::{PlotDimension, PlotTick, plot_ticks};
pub use viewport::PlotViewport;
