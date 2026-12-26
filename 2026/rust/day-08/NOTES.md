# Day 8 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build, real input. Each is the middle of three runs.

## Part 1

| Version | Time |
|---|---|
| Current (build the string) | 2.87 µs |
| Reserve once, copy in place | 729 ns |
| Trace back, as in part 2 | 304 ns |

Use the part 2 method for both parts if you change anything. It would replace `extend_to`,
which the part 2 tests use as a check.

## Part 2

| Version | Time |
|---|---|
| One hop back, then build 28 MB | 1.24 ms |
| One rayon task per letter | 33.4 µs |
| Current (trace back, `isqrt`) | 1.17 µs |
| Trace back, `f64` square root | 325 ns |
| Trace all 16 letters as one range | 278 ns |

Leave it alone. The `f64` root is exact at this size but not for much larger positions.
