//! Renderer-independent line geometry and finite-sample selection.

use crate::view::SeriesView;

use super::{PlotRange, PlotViewport};

/// Shared display domain for paired line series.
///
/// Horizontal and vertical ranges are reduced independently, matching the
/// standalone plot's axis policy. Missing samples remain path breaks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineDomain {
    x: PlotRange,
    y: PlotRange,
}

/// A clipped segment in bottom-left-origin normalized viewport coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineSegment {
    /// Index of the original segment's first sample.
    pub start_index: usize,
    /// Clipped first endpoint.
    pub start: [f64; 2],
    /// Clipped last endpoint.
    pub end: [f64; 2],
}

/// A selected finite sample, retaining its original series and sample indices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineHit {
    /// Source series index.
    pub series: usize,
    /// Source sample index.
    pub sample: usize,
    /// Original scalar coordinates in caller display units.
    pub point: [f64; 2],
}

impl LineDomain {
    /// Reduce borrowed series without allocating.
    ///
    /// Empty or wholly nonfinite axes use the unit range, and constant axes
    /// expand using the shared plotting range policy.
    #[must_use]
    pub fn from_series(series: &[SeriesView<'_, f64, f64>]) -> Self {
        Self {
            x: PlotRange::from_values(
                series
                    .iter()
                    .flat_map(|line| line.coordinates().iter().copied()),
            )
            .unwrap_or_else(PlotRange::unit)
            .expanded(),
            y: PlotRange::from_values(
                series
                    .iter()
                    .flat_map(|line| line.samples().iter().copied()),
            )
            .unwrap_or_else(PlotRange::unit)
            .expanded(),
        }
    }

    /// Display ranges in x, y order.
    #[must_use]
    pub const fn ranges(self) -> [PlotRange; 2] {
        [self.x, self.y]
    }

    fn normalized(self, point: [f64; 2]) -> Option<[f64; 2]> {
        Some([self.x.normalize(point[0])?, self.y.normalize(point[1])?])
    }

    fn intersects(view: PlotViewport) -> bool {
        let origin = view.origin();
        let span = 1.0 / view.zoom();
        origin.iter().all(|&v| v <= 1.0 && v + span >= 0.0)
    }

    /// Stream clipped adjacent finite-sample segments in source order.
    ///
    /// The supplied series must be a member of the domain's source series.
    /// Nonfinite coordinates break adjacency; isolated points do not generate
    /// segments. Segments touching the visible boundary are retained. Geometry
    /// is normalized and clipped before rendering, so offscreen samples do
    /// not require a renderer to accept enormous pixel coordinates.
    pub fn segments<'a>(
        self,
        series: &'a SeriesView<'_, f64, f64>,
        view: PlotViewport,
    ) -> impl Iterator<Item = LineSegment> + 'a {
        let count = if Self::intersects(view) {
            usize::MAX
        } else {
            0
        };
        series
            .coordinates()
            .windows(2)
            .zip(series.samples().windows(2))
            .enumerate()
            .take(count)
            .filter_map(move |(index, (x, y))| {
                let first = view.to_viewport(self.normalized([x[0], y[0]])?)?;
                let last = view.to_viewport(self.normalized([x[1], y[1]])?)?;
                let (start, end) = clip(first, last)?;
                Some(LineSegment {
                    start_index: index,
                    start,
                    end,
                })
            })
    }

    /// Select the nearest visible finite source sample in display pixels.
    ///
    /// The cursor and viewport dimensions use bottom-left-origin display
    /// pixels. The visibility predicate receives the original series index.
    /// Offscreen samples do not compete, even when inside the hit radius.
    /// Equal distances retain the first source index, matching stable
    /// source-order painting. The radius must be positive and finite.
    #[must_use]
    pub fn nearest_sample(
        self,
        series: &[SeriesView<'_, f64, f64>],
        view: PlotViewport,
        size: [u32; 2],
        cursor: [f64; 2],
        radius: f64,
        visible: impl Fn(usize) -> bool,
    ) -> Option<LineHit> {
        let size = size.map(f64::from);
        if size.contains(&0.0)
            || !radius.is_finite()
            || radius <= 0.0
            || !(0.0..=size[0]).contains(&cursor[0])
            || !(0.0..=size[1]).contains(&cursor[1])
            || !Self::intersects(view)
        {
            return None;
        }
        let mut best = None;
        let mut best_distance = 1.0;
        for (series_index, line) in series.iter().enumerate() {
            if !visible(series_index) {
                continue;
            }
            for (sample, (&x, &y)) in line.iter().enumerate() {
                let Some(p) = self.normalized([x, y]).and_then(|p| view.to_viewport(p)) else {
                    continue;
                };
                if !p.iter().all(|v| (0.0..=1.0).contains(v)) {
                    continue;
                }
                let dx = (p[0] * size[0] - cursor[0]) / radius;
                let dy = (p[1] * size[1] - cursor[1]) / radius;
                let distance = dx * dx + dy * dy;
                if distance <= 1.0 && (best.is_none() || distance < best_distance) {
                    best_distance = distance;
                    best = Some(LineHit {
                        series: series_index,
                        sample,
                        point: [x, y],
                    });
                }
            }
        }
        best
    }
}

// Parametric slab clipping of the already bounded display segment. The
// visible viewport intersects the unit data square, limiting the transformed
// endpoint magnitudes even for extreme physical inputs.
fn clip(start: [f64; 2], end: [f64; 2]) -> Option<([f64; 2], [f64; 2])> {
    let mut enter = 0.0_f64;
    let mut exit = 1.0_f64;
    let delta = [end[0] - start[0], end[1] - start[1]];
    for axis in 0..2 {
        let p = start[axis];
        let d = delta[axis];
        if d == 0.0 {
            if !(0.0..=1.0).contains(&p) {
                return None;
            }
            continue;
        }
        let first = -p / d;
        let last = (1.0 - p) / d;
        enter = enter.max(first.min(last));
        exit = exit.min(first.max(last));
        if enter > exit {
            return None;
        }
    }
    let at = |t: f64| core::array::from_fn(|axis| (start[axis] + t * delta[axis]).clamp(0.0, 1.0));
    Some((at(enter), at(exit)))
}
