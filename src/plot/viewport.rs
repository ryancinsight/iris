//! Scientific plot viewport transforms independent of browser input events.

/// Affine transform from normalized plot coordinates to normalized viewport
/// coordinates, with both origins at the bottom left.
///
/// This is display geometry, not a pointer/gesture state machine. Renderers
/// retain their input, surface, device-scale and clipping policies. Coordinates
/// outside the unit square are allowed for off-screen data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlotViewport {
    origin: [f64; 2],
    zoom: f64,
}

impl Default for PlotViewport {
    fn default() -> Self {
        Self::identity()
    }
}

impl PlotViewport {
    /// Minimum supported scientific plot magnification.
    pub const MIN_ZOOM: f64 = 0.2;

    /// Maximum supported scientific plot magnification.
    pub const MAX_ZOOM: f64 = 40.0;

    /// The unpanned, unzoomed view.
    #[must_use]
    pub const fn identity() -> Self {
        Self {
            origin: [0.0; 2],
            zoom: 1.0,
        }
    }

    /// Construct a view with a finite, representable visible interval.
    ///
    /// Returns `None` when the magnification is outside the supported range,
    /// or when either visible interval would overflow or collapse in f64.
    #[must_use]
    pub fn new(origin: [f64; 2], zoom: f64) -> Option<Self> {
        if !(Self::MIN_ZOOM..=Self::MAX_ZOOM).contains(&zoom) {
            return None;
        }
        let span = 1.0 / zoom;
        if origin.iter().all(|&lower| {
            let upper = lower + span;
            lower.is_finite() && upper.is_finite() && upper > lower
        }) {
            Some(Self { origin, zoom })
        } else {
            None
        }
    }

    /// Bottom-left plot coordinate visible at the viewport origin.
    #[must_use]
    pub const fn origin(self) -> [f64; 2] {
        self.origin
    }

    /// Current magnification.
    #[must_use]
    pub const fn zoom(self) -> f64 {
        self.zoom
    }

    /// Transform a plot point to viewport coordinates without clipping.
    ///
    /// Returns `None` for a nonfinite point or an unrepresentable result.
    #[must_use]
    pub fn to_viewport(self, point: [f64; 2]) -> Option<[f64; 2]> {
        finite_pair(core::array::from_fn(|axis| {
            (point[axis] - self.origin[axis]) * self.zoom
        }))
    }

    /// Invert a viewport point to normalized plot coordinates without clipping.
    ///
    /// Returns `None` for a nonfinite point or an unrepresentable result.
    #[must_use]
    pub fn to_plot(self, point: [f64; 2]) -> Option<[f64; 2]> {
        finite_pair(core::array::from_fn(|axis| {
            self.origin[axis] + point[axis] / self.zoom
        }))
    }

    /// Translate displayed content by a normalized viewport displacement.
    ///
    /// Returns a new validated view, leaving the original unchanged on error.
    #[must_use]
    pub fn panned(self, displacement: [f64; 2]) -> Option<Self> {
        Self::new(
            core::array::from_fn(|axis| self.origin[axis] - displacement[axis] / self.zoom),
            self.zoom,
        )
    }

    /// Change magnification around a point in the visible unit viewport.
    ///
    /// The requested positive finite magnification is clamped to the supported
    /// range. The plot coordinate beneath the anchor is preserved up to
    /// floating-point rounding. Invalid anchors or views return `None`.
    #[must_use]
    pub fn zoomed_at(self, anchor: [f64; 2], requested_zoom: f64) -> Option<Self> {
        if !requested_zoom.is_finite()
            || requested_zoom <= 0.0
            || !anchor.iter().all(|v| (0.0..=1.0).contains(v))
        {
            return None;
        }
        let zoom = requested_zoom.clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        if zoom.to_bits() == self.zoom.to_bits() {
            return Some(self);
        }
        let span_delta = 1.0 / self.zoom - 1.0 / zoom;
        Self::new(
            core::array::from_fn(|axis| self.origin[axis] + anchor[axis] * span_delta),
            zoom,
        )
    }
}

fn finite_pair(pair: [f64; 2]) -> Option<[f64; 2]> {
    pair.iter().all(|value| value.is_finite()).then_some(pair)
}
