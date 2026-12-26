# Day 9 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build, real input. Each is the middle of three runs.

The alternatives have their own parsers with fewer checks, so part of each gain comes from that.

## Part 1

| Version | Time |
|---|---|
| Current (worklist from every tile) | 1.29 ms |
| Rescan until nothing changes | 709 µs |
| Worklist from tiles near a known one | 570 µs |
| Same, with a 256-entry lookup table | 483 µs |

Pick the shorter first worklist. The lookup table adds little.

## Part 2

| Version | Time |
|---|---|
| Current (part 1 pass, then joins) | 1.95 ms |
| Same steps on flat arrays | 1.18 ms |
| Flat arrays, no part 1 pass | 755 µs |

Pick the version without the part 1 pass. Part 2 applies the same two rules, so the known
traces can go straight into its worklist.

Each deduction depends on earlier ones nearby, so there is no parallel version.
