//! Plot geometry and finite scalar domains shared by native and browser adapters.

mod axis;
mod scatter;
mod viewport;
pub use axis::PlotAxis;
pub use scatter::ScatterDomain;
pub use viewport::PlotViewport;

/// Closed, finite scalar range in the caller's display units.
///
/// Constant ranges are valid for color scaling. Axis layouts that require
/// a nonzero span should use [`Self::expanded`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlotRange {
    min: f64,
    max: f64,
}

impl PlotRange {
    /// Validate finite, ordered endpoints, including a constant range.
    #[must_use]
    pub fn new(min: f64, max: f64) -> Option<Self> {
        (min.is_finite() && max.is_finite() && min <= max).then_some(Self { min, max })
    }

    /// Reduce a stream of samples without allocating or collecting it.
    ///
    /// Nonfinite values are missing data. Returns `None` if no finite sample
    /// is present; the caller chooses whether a unit-range fallback is suitable.
    #[must_use]
    pub fn from_values(values: impl IntoIterator<Item = f64>) -> Option<Self> {
        let mut finite = values.into_iter().filter(|value| value.is_finite());
        let first = finite.next()?;
        Some(finite.fold(
            Self {
                min: first,
                max: first,
            },
            |range, value| Self {
                min: range.min.min(value),
                max: range.max.max(value),
            },
        ))
    }

    /// Conventional fallback display range.
    #[must_use]
    pub const fn unit() -> Self {
        Self { min: 0.0, max: 1.0 }
    }

    /// Ordered endpoints in the caller's units.
    #[must_use]
    pub const fn bounds(self) -> [f64; 2] {
        [self.min, self.max]
    }

    /// Expand a constant range for axis layout without producing infinity.
    ///
    /// The minimum half-width is 0.5 display units; for large magnitudes use
    /// a relative padding of one machine epsilon instead.
    #[must_use]
    pub fn expanded(self) -> Self {
        if self.min < self.max {
            return self;
        }
        let gap = (self.min.abs() * f64::EPSILON).max(0.5);
        Self {
            min: (self.min - gap).max(-f64::MAX),
            max: (self.max + gap).min(f64::MAX),
        }
    }

    /// Normalize a finite sample into the closed unit interval.
    ///
    /// Values outside the range saturate, constant ranges map to 0.5, and
    /// nonfinite samples return `None`. The overflowing-span path halves
    /// operands before subtraction; the ordinary path preserves subnormals.
    #[must_use]
    pub fn normalize(self, value: f64) -> Option<f64> {
        if !value.is_finite() {
            return None;
        }
        if self.min >= self.max {
            return Some(0.5);
        }
        if value <= self.min {
            return Some(0.0);
        }
        if value >= self.max {
            return Some(1.0);
        }
        let span = self.max - self.min;
        let fraction = if span.is_finite() {
            (value - self.min) / span
        } else {
            (value * 0.5 - self.min * 0.5) / (self.max * 0.5 - self.min * 0.5)
        };
        Some(fraction.clamp(0.0, 1.0))
    }

    /// Interpolate a unit coordinate back into display units.
    ///
    /// Returns `None` for nonfinite or out-of-range coordinates. Exact
    /// endpoints are preserved. An overflowing span is split at its finite
    /// midpoint before interpolation.
    #[must_use]
    pub fn value_at(self, fraction: f64) -> Option<f64> {
        if !(0.0..=1.0).contains(&fraction) {
            return None;
        }
        if fraction <= 0.0 {
            return Some(self.min);
        }
        if fraction >= 1.0 {
            return Some(self.max);
        }
        let span = self.max - self.min;
        let value = if span.is_finite() {
            self.min + fraction * span
        } else {
            let mid = self.min.midpoint(self.max);
            if fraction <= 0.5 {
                self.min + (2.0 * fraction) * (mid - self.min)
            } else {
                mid + (2.0 * fraction - 1.0) * (self.max - mid)
            }
        };
        Some(value.clamp(self.min, self.max))
    }
}
