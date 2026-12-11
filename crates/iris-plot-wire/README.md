# Binary scientific plot transport

Iris owns scientific model admission and visualization laws; Consus owns
byte-order codecs and parsing budgets. The workspace-only iris-plot-wire
adapter owns the versioned heatmap transport envelope. It is deliberately
not a new production storage provider and is not yet published.

## Numeric packet version 1

All integers and f64 values are little endian. No native struct layout,
padding, alignment assumptions, JSON floating-point conversion, derived
edges, or precomputed color pixels are encoded.

| Byte offset | Size | Field |
| --- | ---: | --- |
| 0 | 8 | ASCII IRIS-HM followed by version byte 1 |
| 8 | 4 | Horizontal center count, positive u32 |
| 12 | 4 | Vertical center count, positive u32 |
| 16 | 8 × width | Horizontal f64 center array |
| 16 + 8 × width | 8 × height | Vertical f64 center array |
| 16 + 8 × (width + height) | 8 × width × height | Row-major f64 scalar field |

Numeric packet size is exactly 16 + 8 × (width + height + width × height).
The source field shape is [height, width], with row zero at the bottom of
the scientific plot. The output renderer still owns its pixel orientation.
Every IEEE binary64 bit pattern is preserved in the numeric arrays.
Only finite strictly increasing axes with representable boundaries are
admitted by the shared Iris view after decode.

Labels, title, caller display units and palette selection are carried by the
consumer's metadata rather than duplicated inside the numeric packet.
The packet does not authenticate metadata or the payload. Its structural
admission checks version, positive dimensions, checked arithmetic, Consus
element/byte budgets and exact input length before requesting typed storage.
The caller owns the memory allocation and must separately budget transport
bytes, typed storage, metadata, and rendered pixels together. Malformed
lengths do not change output storage; semantically invalid axes can be
detected after decoded storage is filled.

## Qualification

The tests include a fixed independent byte fixture with negative zero,
subnormal, finite, noncanonical NaN payload and both infinities; every
truncation of that fixture; trailing bytes; resource limits; collapsed axes;
and exact pixel comparison before and after transport. Native and browser
WASM builds must pass. The adapter does not yet embed bytes in standalone
HTML or execute its decoder in a browser. It does not yet support line or
scatter packets. A later renderer leaf will consume the same PlotView
returned by the packet rather than recreating the plot model.
