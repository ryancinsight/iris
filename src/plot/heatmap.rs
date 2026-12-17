//! Scientific heatmap sampling into borrowed, renderer-neutral RGBA8 storage.

use crate::{color::ColorMap, view::ScalarFieldView};

use super::{IntoPlotAxis, PlotAxis, PlotRange, PlotViewport};

/// The source cell beneath a viewport coordinate.
///
/// Missing nonfinite scalar values preserve their cell address but carry
/// no label value and render transparently.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeatmapSample {
    /// Source row (increasing upward in plot coordinates).
    pub row: usize,
    /// Source column (increasing rightward).
    pub column: usize,
    /// Original finite scalar value in caller units.
    pub value: Option<f64>,
}

/// A borrowed scientific field and its display axes and color range.
///
/// The source layout is [vertical samples, horizontal samples], with
/// row zero at the bottom of the scientific plot. That shape is C order on
/// [`crate::view::ScalarFieldView`]: `value_at([row, column])` addresses
/// `row * columns + column`. The output framebuffer
/// has row zero at the top, as required by typical presentation hosts.
/// This contract does not own generic rasterization or browser surfaces.
#[derive(Debug, Clone, Copy)]
pub struct Heatmap<'a> {
    x: PlotAxis<'a>,
    y: PlotAxis<'a>,
    x_range: PlotRange,
    y_range: PlotRange,
    field: ScalarFieldView<'a, f64, 2>,
    color_range: PlotRange,
}

impl<'a> Heatmap<'a> {
    /// Construct a heatmap from validated borrowed axes and scalar storage.
    ///
    /// Returns `None` when the field extents do not match the axes.
    /// The explicit color range remains fixed across viewport changes.
    #[must_use]
    pub fn new<X, Y>(
        horizontal: X,
        vertical: Y,
        field: ScalarFieldView<'a, f64, 2>,
        color_range: PlotRange,
    ) -> Option<Self>
    where
        X: IntoPlotAxis<'a>,
        Y: IntoPlotAxis<'a>,
    {
        let x = horizontal.into_plot_axis();
        let y = vertical.into_plot_axis();
        if field.extents() != &[y.centers().len(), x.centers().len()] {
            return None;
        }
        let [xmin, xmax] = x.bounds();
        let [ymin, ymax] = y.bounds();
        Some(Self {
            x,
            y,
            x_range: PlotRange::new(xmin, xmax)?,
            y_range: PlotRange::new(ymin, ymax)?,
            field,
            color_range,
        })
    }

    /// Locate the source cell using the same transform as frame generation.
    ///
    /// The input is a bottom-left-origin normalized viewport coordinate.
    /// Coordinates outside the viewport or source domain return `None`.
    /// Missing values retain their source index with an absent scalar.
    #[must_use]
    pub fn sample(self, view: PlotViewport, position: [f64; 2]) -> Option<HeatmapSample> {
        if !position.iter().all(|value| (0.0..=1.0).contains(value)) {
            return None;
        }
        let [x, y] = view.to_plot(position)?;
        let column = cell(self.x, self.x_range, x)?;
        let row = cell(self.y, self.y_range, y)?;
        let value = self.field.as_slice()[row * self.x.centers().len() + column];
        Some(HeatmapSample {
            row,
            column,
            value: value.is_finite().then_some(value),
        })
    }

    /// Fill a top-left-origin, row-major straight-alpha RGBA8 framebuffer.
    ///
    /// Each pixel samples its center through the inverse viewport. Cells
    /// use their actual inferred boundaries, including nonuniform axes.
    /// Nonfinite or off-data samples are transparent black; finite values
    /// use the supplied Iris color law and nearest-byte output quantization.
    ///
    /// The target size is [width, height]. The output length must equal
    /// width * height * 4 and column scratch must have at least width slots.
    /// Invalid target sizes return `None` without modifying either buffer.
    ///
    /// Source column lookup is computed once per output column and source
    /// row lookup once per output row. Repeated horizontal cells reuse their
    /// RGBA value; consecutive pixel rows covering the same source row
    /// copy the preceding output row. No heap allocations, per-pixel axis
    /// searches, intermediate raster, or platform calls occur here.
    #[must_use]
    pub fn render_rgba8<M: ColorMap>(
        self,
        map: M,
        view: PlotViewport,
        size: [u32; 2],
        output: &mut [u8],
        column_scratch: &mut [Option<usize>],
    ) -> Option<()> {
        let [width, height] = size;
        let w = usize::try_from(width).ok()?;
        let h = usize::try_from(height).ok()?;
        let row_bytes = w.checked_mul(4)?;
        if w == 0 || h == 0 || row_bytes.checked_mul(h)? != output.len() || column_scratch.len() < w
        {
            return None;
        }
        let columns = &mut column_scratch[..w];
        for (entry, column) in columns.iter_mut().zip(0..width) {
            let t = pixel_center(column, width);
            *entry = view
                .to_plot([t, 0.0])
                .and_then(|point| cell(self.x, self.x_range, point[0]));
        }
        let source_width = self.x.centers().len();
        let mut previous = None;
        for (row, index) in (0..h).zip(0..height) {
            let t = 1.0 - pixel_center(index, height);
            let source_row = view
                .to_plot([0.0, t])
                .and_then(|point| cell(self.y, self.y_range, point[1]));
            let start = row * row_bytes;
            if row > 0 && source_row == previous {
                output.copy_within(start - row_bytes..start, start);
            } else {
                let pixels = &mut output[start..start + row_bytes];
                if let Some(source_row) = source_row {
                    let source_start = source_row * source_width;
                    let source = &self.field.as_slice()[source_start..source_start + source_width];
                    paint_row(map, self.color_range, source, columns, pixels);
                } else {
                    pixels.fill(0);
                }
            }
            previous = source_row;
        }
        Some(())
    }
}

fn pixel_center(index: u32, count: u32) -> f64 {
    (f64::from(index) + 0.5) / f64::from(count)
}

fn cell(axis: PlotAxis<'_>, range: PlotRange, fraction: f64) -> Option<usize> {
    axis.locate(range.value_at(fraction)?)
}

fn color<M: ColorMap>(map: M, range: PlotRange, value: f64) -> [u8; 4] {
    range
        .color(map, value)
        .map_or([0; 4], crate::color::Rgba::to_rgba8)
}

fn paint_row<M: ColorMap>(
    map: M,
    range: PlotRange,
    source: &[f64],
    columns: &[Option<usize>],
    pixels: &mut [u8],
) {
    let mut previous = None;
    let mut rgba = [0; 4];
    for (pixel, &column) in pixels.chunks_exact_mut(4).zip(columns) {
        if column != previous {
            rgba = column.map_or([0; 4], |index| color(map, range, source[index]));
            previous = column;
        }
        pixel.copy_from_slice(&rgba);
    }
}
