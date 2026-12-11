//! Allocation-free binary numeric transport for validated Iris plot views.
//!
//! Iris owns scientific model validation; Consus owns endian conversion and
//! parse budgets. This adapter owns only the versioned plot transport envelope.
//! Labels and color policy remain separate from the binary numeric payload.

#![no_std]
#![forbid(unsafe_code)]

use consus_core::{ByteOrder, ParseBudget, decode_each, read_integer, write_integer};
use core::fmt;

mod lines;
mod scatter;

use iris::{
    plot::{ColorScale, PlotDataError, PlotKind, PlotView},
    view::ScalarFieldView,
};
pub use lines::{DecodedLines, LineEncoder, LinePacket};
pub use scatter::{ScatterEncoder, ScatterPacket, ScatterStyle};

const MAGIC: &[u8; 8] = b"IRIS-HM\x01";
const HEADER: usize = 16;
const ORDER: ByteOrder = ByteOrder::LittleEndian;
const SCALAR_BYTES: usize = 8;

/// Failure at the scientific plot numeric transport boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireError {
    /// The source model is not a heatmap.
    NotHeatmap,
    /// The source model is not a line plot.
    NotLines,
    /// The source model is not a scatter plot.
    NotScatter,
    /// Scalar-color metadata does not match the numeric packet.
    StyleMismatch,
    /// Magic, version, or shape fields are invalid.
    InvalidHeader,
    /// The declared shape or byte length cannot be represented.
    SizeOverflow,
    /// The declared numeric payload exceeds the Consus parse budget.
    BudgetExceeded,
    /// The encoded input or caller's output storage has the wrong length.
    LengthMismatch {
        /// Required length in the units of the relevant buffer.
        expected: usize,
        /// Actual length in the same units.
        actual: usize,
    },
    /// Decoded display axes or field cannot form a validated Iris plot.
    InvalidPlot(PlotDataError),
}

impl fmt::Display for WireError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotHeatmap => formatter.write_str("expected heatmap"),
            Self::NotLines => formatter.write_str("expected line plot"),
            Self::NotScatter => formatter.write_str("expected scatter plot"),
            Self::StyleMismatch => {
                formatter.write_str("scatter color metadata differs from packet")
            }
            Self::InvalidHeader => formatter.write_str("invalid plot wire header"),
            Self::SizeOverflow => formatter.write_str("plot wire size overflow"),
            Self::BudgetExceeded => formatter.write_str("plot wire exceeds parse budget"),
            Self::LengthMismatch { expected, actual } => {
                write!(formatter, "expected length {expected}, received {actual}")
            }
            Self::InvalidPlot(error) => error.fmt(formatter),
        }
    }
}

impl core::error::Error for WireError {}

#[derive(Debug, Clone, Copy)]
struct Layout {
    width: u32,
    height: u32,
    scalars: usize,
    bytes: usize,
}

impl Layout {
    fn new(width: u32, height: u32, budget: ParseBudget) -> Result<Self, WireError> {
        if width == 0 || height == 0 {
            return Err(WireError::InvalidHeader);
        }
        // The sum of the two maximum u32 extents and their product is
        // exactly u64::MAX, so this computation cannot wrap.
        let w = u64::from(width);
        let h = u64::from(height);
        let count = w * h + w + h;
        let (scalars, bytes) = checked_payload(count, 16, budget)?;
        Ok(Self {
            width,
            height,
            scalars,
            bytes,
        })
    }

    fn shape(self) -> [usize; 2] {
        // Admission through the scalar budget proved each positive extent
        // fits usize, as each is smaller than the admitted scalar count.
        [
            usize::try_from(self.height).expect("admitted height"),
            usize::try_from(self.width).expect("admitted width"),
        ]
    }
}

fn checked_payload(
    count: u64,
    prefix: u64,
    budget: ParseBudget,
) -> Result<(usize, usize), WireError> {
    let bytes = count
        .checked_mul(8)
        .and_then(|size| size.checked_add(prefix))
        .ok_or(WireError::SizeOverflow)?;
    let scalars = budget
        .checked_elements(count, SCALAR_BYTES, "plot scalars")
        .map_err(|_| WireError::BudgetExceeded)?;
    let bytes = budget
        .checked_bytes(bytes, "plot packet")
        .map_err(|_| WireError::BudgetExceeded)?;
    Ok((scalars, bytes))
}

fn encode_scalars(
    target: &mut [u8],
    values: impl IntoIterator<Item = f64>,
) -> Result<(), WireError> {
    for (bytes, value) in target.chunks_exact_mut(SCALAR_BYTES).zip(values) {
        write_integer(bytes, value, ORDER).ok_or(WireError::InvalidHeader)?;
    }
    Ok(())
}

fn decode_scalars(payload: &[u8], storage: &mut [f64]) -> Result<(), WireError> {
    let expected = storage
        .len()
        .checked_mul(SCALAR_BYTES)
        .ok_or(WireError::SizeOverflow)?;
    exact_length(expected, payload.len())?;
    let mut slots = storage.iter_mut();
    decode_each::<f64>(payload, ORDER, |value| {
        if let Some(slot) = slots.next() {
            *slot = value;
        }
    })
    .ok_or(WireError::InvalidHeader)
}

fn exact_length(expected: usize, actual: usize) -> Result<(), WireError> {
    if expected == actual {
        Ok(())
    } else {
        Err(WireError::LengthMismatch { expected, actual })
    }
}

/// An admitted borrowed heatmap for binary numeric encoding.
///
/// The little-endian v1 envelope has an eight-byte magic/version marker,
/// width and height as two u32 values, followed by width x centers, height y
/// centers and width-times-height row-major f64 values. IEEE binary64 bit
/// patterns, including missing values and signed zero, are preserved.
#[derive(Debug, Clone, Copy)]
pub struct HeatmapEncoder<'a> {
    layout: Layout,
    x: &'a [f64],
    y: &'a [f64],
    values: &'a [f64],
}

impl<'a> HeatmapEncoder<'a> {
    /// Borrow the numeric arrays from an existing validated plot.
    ///
    /// # Errors
    /// Returns an error for a non-heatmap, a size overflow, or a budget excess.
    pub fn new(plot: PlotView<'a>, budget: ParseBudget) -> Result<Self, WireError> {
        let PlotKind::Heatmap { x, y, field, .. } = plot.kind() else {
            return Err(WireError::NotHeatmap);
        };
        let x = x.centers();
        let y = y.centers();
        let width = u32::try_from(x.len()).map_err(|_| WireError::SizeOverflow)?;
        let height = u32::try_from(y.len()).map_err(|_| WireError::SizeOverflow)?;
        Ok(Self {
            layout: Layout::new(width, height, budget)?,
            x,
            y,
            values: field.as_slice(),
        })
    }

    /// Exact number of bytes required for the encoded packet.
    #[must_use]
    pub const fn byte_len(self) -> usize {
        self.layout.bytes
    }

    /// Encode directly into caller-owned bytes, with no intermediate allocation.
    ///
    /// # Errors
    /// Returns a length mismatch without modifying the target when its size
    /// differs from the exact packet length.
    pub fn encode_into(self, output: &mut [u8]) -> Result<(), WireError> {
        exact_length(self.byte_len(), output.len())?;
        output[..8].copy_from_slice(MAGIC);
        write_integer(&mut output[8..12], self.layout.width, ORDER)
            .ok_or(WireError::InvalidHeader)?;
        write_integer(&mut output[12..HEADER], self.layout.height, ORDER)
            .ok_or(WireError::InvalidHeader)?;
        let values = self.x.iter().chain(self.y).chain(self.values).copied();
        encode_scalars(&mut output[HEADER..], values)
    }
}

/// A structurally admitted borrowed binary heatmap packet.
///
/// No numeric array is allocated by admission. Display-axis validation takes
/// place in Iris after decoding to caller-provided typed storage.
#[derive(Debug, Clone, Copy)]
pub struct HeatmapPacket<'a> {
    layout: Layout,
    payload: &'a [u8],
}

impl<'a> HeatmapPacket<'a> {
    /// Admit the header, exact packet length and resource budget.
    ///
    /// # Errors
    /// Rejects invalid versions, empty extents, overflow, budget excess,
    /// truncated data and trailing bytes.
    pub fn new(bytes: &'a [u8], budget: ParseBudget) -> Result<Self, WireError> {
        let header = bytes.get(..HEADER).ok_or(WireError::InvalidHeader)?;
        if &header[..8] != MAGIC {
            return Err(WireError::InvalidHeader);
        }
        let width = read_integer::<u32>(&header[8..12], ORDER).ok_or(WireError::InvalidHeader)?;
        let height = read_integer::<u32>(&header[12..], ORDER).ok_or(WireError::InvalidHeader)?;
        let layout = Layout::new(width, height, budget)?;
        exact_length(layout.bytes, bytes.len())?;
        Ok(Self {
            layout,
            payload: &bytes[HEADER..],
        })
    }

    /// Source shape in vertical, horizontal order.
    #[must_use]
    pub fn shape(self) -> [usize; 2] {
        self.layout.shape()
    }

    /// Exact count of f64 slots for both axes and the scalar field.
    #[must_use]
    pub const fn scalar_count(self) -> usize {
        self.layout.scalars
    }

    /// Decode into caller-owned numeric storage and borrow the shared plot view.
    ///
    /// Metadata is supplied separately and no derived edges or colors are
    /// transmitted. Values stay in their original units and bit patterns.
    ///
    /// # Errors
    /// Wrong storage length is rejected before writing. Invalid decoded axes
    /// return an Iris plot error after the storage has been populated.
    pub fn decode_into<'b>(
        self,
        storage: &'b mut [f64],
        title: &'b str,
        labels: [&'b str; 2],
        scale: ColorScale<'b>,
    ) -> Result<PlotView<'b>, WireError> {
        exact_length(self.scalar_count(), storage.len())?;
        decode_scalars(self.payload, storage)?;
        let [height, width] = self.shape();
        let (x, remainder) = storage.split_at(width);
        let (y, values) = remainder.split_at(height);
        let field = ScalarFieldView::new(values, [height, width])
            .map_err(|_| WireError::InvalidPlot(PlotDataError::ShapeMismatch))?;
        PlotView::heatmap(title, labels, x, y, field, scale).map_err(WireError::InvalidPlot)
    }
}
