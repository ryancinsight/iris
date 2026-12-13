//! Shared envelope constants and scalar codecs for every plot packet kind.

use consus_core::{ByteOrder, ParseBudget, decode_each, write_integer};

use crate::WireError;

/// Bytes of magic/version marker plus the two u32 shape fields.
pub(crate) const HEADER: usize = 16;
/// Every packet field is little-endian.
pub(crate) const ORDER: ByteOrder = ByteOrder::LittleEndian;
/// Width of one IEEE binary64 scalar.
pub(crate) const SCALAR_BYTES: usize = 8;

pub(crate) fn checked_payload(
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

pub(crate) fn encode_scalars(
    target: &mut [u8],
    values: impl IntoIterator<Item = f64>,
) -> Result<(), WireError> {
    for (bytes, value) in target.chunks_exact_mut(SCALAR_BYTES).zip(values) {
        write_integer(bytes, value, ORDER).ok_or(WireError::InvalidHeader)?;
    }
    Ok(())
}

pub(crate) fn decode_scalars(payload: &[u8], storage: &mut [f64]) -> Result<(), WireError> {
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

pub(crate) fn exact_length(expected: usize, actual: usize) -> Result<(), WireError> {
    if expected == actual {
        Ok(())
    } else {
        Err(WireError::LengthMismatch { expected, actual })
    }
}
