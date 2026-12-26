# Day 7 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build, real input. Each is the middle of three runs.

The tables below were measured before the parsing moved to nom. The current version now
takes 210 µs for part 1. Part 2 is unchanged.

The alternatives have their own parsers with fewer checks, so part of each gain comes from that.

## Part 1

| Version | Time |
|---|---|
| Current (repeated sweeps) | 271 µs |
| Waiting list per name | 102 µs |
| Start at SHOVEL, look up what it needs | 96.4 µs |
| Repeated sweeps, names as numbers | 88.2 µs |

Pick names as numbers. The cleverer orders are no faster.

## Part 2

| Version | Time |
|---|---|
| Current (elimination) | 5.2 ms |
| Names as numbers, sorted vectors | 873 µs |
| Plus index, shortest equation first | 270 µs |
| Plus an index of mentions | 225 µs |

Pick the index of mentions. It goes straight to the equations that contain a name.
Taking the shortest equation first doesn't pay for its queue.
