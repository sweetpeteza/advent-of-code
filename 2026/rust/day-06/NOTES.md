# Day 6 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build, real input. Each is the middle of three runs.

## Part 1

| Version | Time |
|---|---|
| Current (hash maps, four searches) | 1.24 ms |
| Arrays by ID, four searches in parallel | 193 µs |
| Arrays by ID, four searches | 113 µs |
| Arrays by ID, three searches | 99.6 µs |
| Row by row, stop at the middle | 83.1 µs |

Arrays give most of the gain, since IDs only go up to 2026. Three corners are enough to
fix the middle. The searches are too short to run in parallel.

## Part 2

| Version | Time |
|---|---|
| Current (hash maps, two searches) | 880 µs |
| Arrays by ID, four positions only | 90.9 µs |
| Row by row, whole grid | 87.8 µs |

The two alternatives are about equal. Arrays are the smaller change.
