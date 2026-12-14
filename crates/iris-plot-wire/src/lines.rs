//! Ragged paired line series in source-series order.

use consus_core::{ParseBudget, read_integer, write_integer};
use iris::{
    plot::{PlotKind, PlotView},
    view::SeriesView,
};

use crate::{
    WireError,
    envelope::{HEADER, ORDER, checked_payload, decode_scalars, encode_scalars, exact_length},
};

const MAGIC: &[u8; 8] = b"IRIS-LN\x01";
const LENGTH_BYTES: usize = 4;

fn prefix(series: u32, budget: ParseBudget) -> Result<usize, WireError> {
    let count = budget
        .checked_elements(u64::from(series), LENGTH_BYTES, "line series")
        .map_err(|_| WireError::BudgetExceeded)?;
    count
        .checked_mul(LENGTH_BYTES)
        .and_then(|bytes| bytes.checked_add(HEADER))
        .ok_or(WireError::SizeOverflow)
}

fn add_pairs(total: u64, count: u32) -> Result<u64, WireError> {
    total
        .checked_add(u64::from(count) * 2)
        .ok_or(WireError::SizeOverflow)
}

fn counts(table: &[u8]) -> impl ExactSizeIterator<Item = u32> + '_ {
    table
        .chunks_exact(LENGTH_BYTES)
        .map(|entry| read_integer(entry, ORDER).expect("admitted four-byte count"))
}

/// Borrowed encoder for a ragged collection of paired line series.
#[derive(Debug, Clone, Copy)]
pub struct LineEncoder<'a> {
    series: &'a [SeriesView<'a, f64, f64>],
    count: u32,
    prefix: usize,
    bytes: usize,
}

impl<'a> LineEncoder<'a> {
    /// Admit series lengths and aggregate scalar storage under the budget.
    ///
    /// # Errors
    /// Rejects non-line plots, unrepresentable sizes, and budget excess.
    pub fn new(plot: PlotView<'a>, budget: ParseBudget) -> Result<Self, WireError> {
        let PlotKind::Lines { series, .. } = plot.kind() else {
            return Err(WireError::NotLines);
        };
        let count = u32::try_from(series.len()).map_err(|_| WireError::SizeOverflow)?;
        let prefix = prefix(count, budget)?;
        let scalars = series.iter().try_fold(0_u64, |total, view| {
            let length =
                u32::try_from(view.coordinates().len()).map_err(|_| WireError::SizeOverflow)?;
            add_pairs(total, length)
        })?;
        let (_, bytes) = checked_payload(
            scalars,
            u64::try_from(prefix).map_err(|_| WireError::SizeOverflow)?,
            budget,
        )?;
        Ok(Self {
            series,
            count,
            prefix,
            bytes,
        })
    }

    /// Exact encoded length in bytes.
    #[must_use]
    pub const fn byte_len(self) -> usize {
        self.bytes
    }

    /// Encode into exact caller-owned storage, without temporary scalar buffers.
    ///
    /// # Errors
    /// Rejects a length mismatch before writing.
    pub fn encode_into(self, output: &mut [u8]) -> Result<(), WireError> {
        exact_length(self.byte_len(), output.len())?;
        output[..8].copy_from_slice(MAGIC);
        write_integer(&mut output[8..12], self.count, ORDER).ok_or(WireError::InvalidHeader)?;
        output[12..HEADER].fill(0);
        let (header, payload) = output.split_at_mut(self.prefix);
        for (entry, view) in header[HEADER..]
            .chunks_exact_mut(LENGTH_BYTES)
            .zip(self.series)
        {
            let count =
                u32::try_from(view.coordinates().len()).map_err(|_| WireError::SizeOverflow)?;
            write_integer(entry, count, ORDER).ok_or(WireError::InvalidHeader)?;
        }
        encode_scalars(
            payload,
            self.series
                .iter()
                .flat_map(|view| view.coordinates().iter().chain(view.samples()).copied()),
        )
    }
}

/// Admitted ragged line packet. Empty series and nonfinite samples are retained.
#[derive(Debug, Clone, Copy)]
pub struct LinePacket<'a> {
    table: &'a [u8],
    payload: &'a [u8],
    scalars: usize,
}

impl<'a> LinePacket<'a> {
    /// Validate the header, length table, scalar count and exact packet length.
    ///
    /// # Errors
    /// Rejects unsupported versions, flags, truncated tables, arithmetic
    /// overflow, inconsistent lengths and resource-limit violations.
    pub fn new(bytes: &'a [u8], budget: ParseBudget) -> Result<Self, WireError> {
        let header = bytes.get(..HEADER).ok_or(WireError::InvalidHeader)?;
        if &header[..8] != MAGIC || header[12..] != [0; 4] {
            return Err(WireError::InvalidHeader);
        }
        let count = read_integer::<u32>(&header[8..12], ORDER).ok_or(WireError::InvalidHeader)?;
        let prefix = prefix(count, budget)?;
        let table = bytes.get(HEADER..prefix).ok_or(WireError::InvalidHeader)?;
        let count = counts(table).try_fold(0_u64, add_pairs)?;
        let (scalars, length) = checked_payload(
            count,
            u64::try_from(prefix).map_err(|_| WireError::SizeOverflow)?,
            budget,
        )?;
        exact_length(length, bytes.len())?;
        Ok(Self {
            table,
            payload: &bytes[prefix..],
            scalars,
        })
    }

    /// Number of source series, including empty ones.
    #[must_use]
    pub fn series_count(self) -> usize {
        self.table.len() / LENGTH_BYTES
    }

    /// Number of f64 slots required for all coordinates and samples.
    #[must_use]
    pub const fn scalar_count(self) -> usize {
        self.scalars
    }

    /// Decode directly into a reusable scalar buffer.
    ///
    /// # Errors
    /// Rejects inconsistent storage before writing.
    pub fn decode_into<'b>(
        self,
        storage: &'b mut [f64],
    ) -> Result<DecodedLines<'a, 'b>, WireError> {
        exact_length(self.scalars, storage.len())?;
        decode_scalars(self.payload, storage)?;
        Ok(DecodedLines {
            table: self.table,
            values: storage,
        })
    }
}

/// Admitted line storage; series views are constructed in one pass.
///
/// Names remain separate metadata. Consumers can collect the returned
/// borrowed views in their own descriptor array, then use `PlotView::lines`.
#[derive(Debug, Clone, Copy)]
pub struct DecodedLines<'packet, 'data> {
    table: &'packet [u8],
    values: &'data [f64],
}

impl DecodedLines<'_, '_> {
    /// Stream borrowed series in source order with caller-supplied names.
    ///
    /// Returns `None` when the number of names differs from the series count.
    /// No numeric data is copied; each yielded `SeriesView` borrows a pair.
    ///
    /// # Panics
    /// A panic would indicate an internal violation of the admitted length-table
    /// invariant. No successfully admitted packet and matching names can panic.
    #[must_use]
    pub fn series<'a>(
        &'a self,
        names: &'a [&'a str],
    ) -> Option<impl ExactSizeIterator<Item = SeriesView<'a, f64, f64>> + 'a> {
        if names.len() != self.table.len() / LENGTH_BYTES {
            return None;
        }
        let mut remaining = self.values;
        Some(counts(self.table).zip(names).map(move |(count, &name)| {
            let count = usize::try_from(count).expect("admitted pair count");
            let (coordinates, tail) = remaining.split_at(count);
            let (samples, tail) = tail.split_at(count);
            remaining = tail;
            SeriesView::new(name, coordinates, samples).expect("equal admitted pair lengths")
        }))
    }
}
