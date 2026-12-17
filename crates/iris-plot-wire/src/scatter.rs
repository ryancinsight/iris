//! Contiguous point records and optional scalar colors.

use aequitas::unit::LinearUnit;
use consus_core::{ParseBudget, read_integer, write_integer};
use iris::{
    color::Rgba,
    plot::{ColorScale, MarkerStyle, PlotKind, PlotView, ScatterX, ScatterY, ScatterZ},
};

use crate::{
    WireError,
    envelope::{
        HEADER, ORDER, SCALAR_BYTES, checked_payload, decode_scalars, encode_scalars, exact_length,
    },
};

const MAGIC: &[u8; 8] = b"IRIS-SC\x01";

/// Renderer metadata accompanying a scatter packet's numeric arrays.
#[derive(Debug, Clone, Copy)]
pub enum ScatterStyle<'a> {
    /// One color for every point.
    Solid {
        /// Display color.
        color: Rgba,
        /// Marker radius in display pixels.
        radius: u8,
    },
    /// Scalar color for every point.
    Scaled {
        /// Color law and label.
        scale: ColorScale<'a>,
        /// Marker radius in display pixels.
        radius: u8,
    },
}

#[derive(Debug, Clone, Copy)]
struct Layout {
    count: u32,
    scaled: bool,
    bytes: usize,
}

impl Layout {
    fn new(count: u32, scaled: bool, budget: ParseBudget) -> Result<Self, WireError> {
        let scalars = u64::from(count) * if scaled { 4 } else { 3 };
        let (_, bytes) = checked_payload(scalars, 16, budget)?;
        Ok(Self {
            count,
            scaled,
            bytes,
        })
    }

    fn count(self) -> usize {
        usize::try_from(self.count).expect("admitted scatter count")
    }

    fn color_count(self) -> usize {
        if self.scaled { self.count() } else { 0 }
    }
}

/// Borrowed scatter encoder with interleaved xyz points and optional scalars.
#[derive(Debug, Clone, Copy)]
pub struct ScatterEncoder<'a> {
    layout: Layout,
    points: &'a [[f64; 3]],
    values: &'a [f64],
}

impl<'a> ScatterEncoder<'a> {
    /// Admit the plot's numeric storage under the caller's budget.
    ///
    /// # Errors
    /// Returns an error for a non-scatter plot, overflow, or budget excess.
    pub fn new(plot: PlotView<'a>, budget: ParseBudget) -> Result<Self, WireError> {
        let PlotKind::Scatter { points, style, .. } = plot.kind() else {
            return Err(WireError::NotScatter);
        };
        let count = u32::try_from(points.len()).map_err(|_| WireError::SizeOverflow)?;
        let (scaled, values) = match style {
            MarkerStyle::Solid { .. } => (false, &[][..]),
            MarkerStyle::Scaled { values, .. } => (true, values),
        };
        Ok(Self {
            layout: Layout::new(count, scaled, budget)?,
            points,
            values,
        })
    }

    /// Exact encoded length in bytes.
    #[must_use]
    pub const fn byte_len(self) -> usize {
        self.layout.bytes
    }

    /// Encode into exact caller-owned storage.
    ///
    /// # Errors
    /// Rejects a length mismatch before writing.
    pub fn encode_into(self, output: &mut [u8]) -> Result<(), WireError> {
        exact_length(self.byte_len(), output.len())?;
        output[..8].copy_from_slice(MAGIC);
        write_integer(&mut output[8..12], self.layout.count, ORDER)
            .ok_or(WireError::InvalidHeader)?;
        write_integer(
            &mut output[12..HEADER],
            u32::from(self.layout.scaled),
            ORDER,
        )
        .ok_or(WireError::InvalidHeader)?;
        encode_scalars(
            &mut output[HEADER..],
            self.points
                .as_flattened()
                .iter()
                .chain(self.values)
                .copied(),
        )
    }
}

/// Structurally admitted scatter packet; point indices retain input order.
#[derive(Debug, Clone, Copy)]
pub struct ScatterPacket<'a> {
    layout: Layout,
    payload: &'a [u8],
}

impl<'a> ScatterPacket<'a> {
    /// Validate the exact version, flags, length and resource budget.
    ///
    /// # Errors
    /// Rejects malformed headers, unsupported flags, and inconsistent sizes.
    pub fn new(bytes: &'a [u8], budget: ParseBudget) -> Result<Self, WireError> {
        let header = bytes.get(..HEADER).ok_or(WireError::InvalidHeader)?;
        if &header[..8] != MAGIC {
            return Err(WireError::InvalidHeader);
        }
        let count = read_integer::<u32>(&header[8..12], ORDER).ok_or(WireError::InvalidHeader)?;
        let scaled = match read_integer::<u32>(&header[12..], ORDER) {
            Some(0) => false,
            Some(1) => true,
            _ => return Err(WireError::InvalidHeader),
        };
        let layout = Layout::new(count, scaled, budget)?;
        exact_length(layout.bytes, bytes.len())?;
        Ok(Self {
            layout,
            payload: &bytes[HEADER..],
        })
    }

    /// Exact number of xyz point records.
    #[must_use]
    pub fn point_count(self) -> usize {
        self.layout.count()
    }

    /// Exact number of additional scalar color values, possibly zero.
    #[must_use]
    pub fn color_count(self) -> usize {
        self.layout.color_count()
    }

    /// Whether the packet uses scalar coloring, including an empty scatter.
    #[must_use]
    pub const fn is_scaled(self) -> bool {
        self.layout.scaled
    }

    /// Decode into separate caller-owned point and color arrays.
    ///
    /// # Errors
    /// Rejects inconsistent storage lengths and mismatched color metadata
    /// before writing. Iris validates the resulting marker style.
    pub fn decode_into<'b, D, U>(
        self,
        points: &'b mut [[f64; 3]],
        values: &'b mut [f64],
        title: &'b str,
        labels: [&'b str; 3],
        style: ScatterStyle<'b>,
    ) -> Result<PlotView<'b>, WireError>
    where
        U: LinearUnit<D>,
    {
        exact_length(self.point_count(), points.len())?;
        exact_length(self.color_count(), values.len())?;
        if self.is_scaled() != matches!(style, ScatterStyle::Scaled { .. }) {
            return Err(WireError::StyleMismatch);
        }
        let bytes = points.len() * 3 * SCALAR_BYTES;
        let (coordinates, colors) = self.payload.split_at(bytes);
        decode_scalars(coordinates, points.as_flattened_mut())?;
        decode_scalars(colors, values)?;
        let style = match style {
            ScatterStyle::Solid { color, radius } => MarkerStyle::Solid { color, radius },
            ScatterStyle::Scaled { scale, radius } => MarkerStyle::Scaled {
                values,
                scale,
                radius,
            },
        };
        PlotView::scatter(
            title,
            ScatterX::<U>::new::<D>(labels[0]),
            ScatterY::<U>::new::<D>(labels[1]),
            ScatterZ::<U>::new::<D>(labels[2]),
            points,
            style,
        )
        .map_err(WireError::InvalidPlot)
    }
}
