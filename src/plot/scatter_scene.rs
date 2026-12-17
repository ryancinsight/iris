//! Scientific scatter scene admission, color and projected-marker streaming.

use crate::color::{NamedColorMap, Rgba};

use super::{
    MarkerStyle, PlotKind, PlotRange, PlotView, ProjectedMarker, ScatterCamera, ScatterDomain,
};

/// Borrowed scientific scatter scene with one fixed color range.
///
/// The point domain includes all complete finite coordinates, even if a
/// marker lacks a finite color sample. The color domain is reduced separately
/// from all finite scalar samples, matching the existing HTML legend policy.
/// Missing or fully transparent markers do not enter the painted scene.
#[derive(Debug, Clone, Copy)]
pub struct ScatterScene<'a> {
    points: &'a [[f64; 3]],
    paint: Paint<'a>,
    domain: ScatterDomain,
    radius: u8,
}

#[derive(Debug, Clone, Copy)]
enum Paint<'a> {
    Solid([u8; 4]),
    Scaled {
        values: &'a [f64],
        map: NamedColorMap,
        range: PlotRange,
    },
}

/// A projected and colored marker ready for a renderer's painter-order pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColoredMarker {
    /// Pixel center, camera depth, and original source index.
    pub projected: ProjectedMarker,
    /// Straight-alpha, sRGB-encoded output channels.
    pub rgba: [u8; 4],
}

impl<'a> ScatterScene<'a> {
    /// Borrow a validated scatter view and reduce its fixed domains once.
    ///
    /// Returns `None` for another plot type. Empty and wholly nonfinite
    /// scatters remain valid and yield no markers.
    #[must_use]
    pub fn new(view: PlotView<'a>) -> Option<Self> {
        let PlotKind::Scatter { points, style, .. } = view.kind() else {
            return None;
        };
        let (paint, radius) = match style {
            MarkerStyle::Solid { color, radius } => (Paint::Solid(color.to_rgba8()), radius),
            MarkerStyle::Scaled {
                values,
                scale,
                radius,
            } => (
                Paint::Scaled {
                    values,
                    map: scale.map,
                    range: PlotRange::from_values(values.iter().copied())
                        .unwrap_or_else(PlotRange::unit),
                },
                radius,
            ),
        };
        Some(Self {
            points,
            paint,
            domain: ScatterDomain::from_admitted_points(points)
                .unwrap_or_else(|| ScatterDomain::from_ranges([PlotRange::unit(); 3])),
            radius,
        })
    }

    /// Fixed coordinate domain, independent of the camera.
    #[must_use]
    pub const fn domain(self) -> ScatterDomain {
        self.domain
    }

    /// Marker radius in display pixels.
    #[must_use]
    pub const fn radius(self) -> u8 {
        self.radius
    }

    /// Fixed scalar legend domain, absent for solid-colored markers.
    #[must_use]
    pub const fn color_range(self) -> Option<PlotRange> {
        match self.paint {
            Paint::Solid(_) => None,
            Paint::Scaled { range, .. } => Some(range),
        }
    }

    /// Stream visible markers in source-index order without allocation.
    ///
    /// The viewport has top-left origin and extent [width, height] in the
    /// camera's pixel coordinates. A circle intersecting its closed rectangle
    /// is retained, including partial edge markers. Renderers clip actual
    /// pixels and sort these markers with the shared painter comparator.
    pub fn markers(
        self,
        camera: ScatterCamera,
        size: [u32; 2],
    ) -> impl Iterator<Item = ColoredMarker> + 'a {
        let extent = size.map(f64::from);
        let radius = f64::from(self.radius);
        self.points
            .iter()
            .copied()
            .enumerate()
            .take(if size.contains(&0) {
                0
            } else {
                self.points.len()
            })
            .filter_map(move |(index, point)| {
                let projected = camera.project(self.domain, index, point)?;
                let [x, y] = projected.pixels();
                let closest = [x.clamp(0.0, extent[0]), y.clamp(0.0, extent[1])];
                if !projected.contains(closest, radius) {
                    return None;
                }
                let rgba = self.paint.color(index)?;
                if rgba[3] == 0 {
                    return None;
                }
                Some(ColoredMarker { projected, rgba })
            })
    }

    /// Select the frontmost visible marker containing a viewport cursor.
    ///
    /// Uses the same admission, color and radius as drawing. No intermediate
    /// sorting or allocation is necessary, and equal depths resolve to the
    /// later original source index.
    #[must_use]
    pub fn hit(
        self,
        camera: ScatterCamera,
        size: [u32; 2],
        cursor: [f64; 2],
    ) -> Option<ColoredMarker> {
        if !(0.0..=f64::from(size[0])).contains(&cursor[0])
            || !(0.0..=f64::from(size[1])).contains(&cursor[1])
        {
            return None;
        }
        let radius = f64::from(self.radius);
        self.markers(camera, size)
            .filter(|marker| marker.projected.contains(cursor, radius))
            .max_by(|a, b| a.projected.painter_order(&b.projected))
    }
}

impl Paint<'_> {
    fn color(self, index: usize) -> Option<[u8; 4]> {
        match self {
            Self::Solid(rgba) => Some(rgba),
            Self::Scaled { values, map, range } => {
                range.color(map, *values.get(index)?).map(Rgba::to_rgba8)
            }
        }
    }
}
