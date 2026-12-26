# Day 11 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build, real input. Each is the middle of three runs.

The alternatives have their own parsers with fewer checks, so part of each gain comes from that.

## Part 1

| Version | Time |
|---|---|
| Current (parse, then fold) | 10.1 µs |
| Run each line as it is parsed | 8.17 µs |
| Same, reading raw bytes | 1.58 µs |

Leave it alone.

## Part 2

| Version | Time |
|---|---|
| Current (sort at every instruction) | 394 µs |
| Merge, drop values that can't reach 2026 | 84.1 µs |
| Merge the two sides | 53.7 µs |

Pick the merge. After a cut, a shift or a flip, both sides are still in order, so they can
be joined in one pass. Dropping values costs more than it saves.

Each instruction needs the one before it, so there is no parallel version.
