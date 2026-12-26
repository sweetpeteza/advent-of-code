# Day 4 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build, real input. Each is the middle of three runs.

The tables below were measured before the parsing moved to nom. The current version now
takes 262 µs for part 1 and 227 µs for part 2.

## Part 1

| Version | Time |
|---|---|
| Current (`skip` + `step_by`) | 108 µs |
| `step_by` on a slice | 91.9 µs |
| Rule out gaps between different colours | 87 µs |
| Slice, barcodes in parallel | 106 µs |

Leave it alone. The barcodes have at most 8 colours, and threads gain nothing.

## Part 2

| Version | Time |
|---|---|
| Current (`skip` + `step_by`) | 91 µs |
| `step_by` on a slice | 53.2 µs |
| Slice, lengths in parallel | 393 µs |
| One known colour per column | 1.12 ms |

Pick the slice if you change anything: `barcode[start..].iter().step_by(length)` on bytes.
The parallel version is slower, and so is the one that keeps a colour per column.
