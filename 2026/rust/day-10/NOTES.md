# Day 10 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build, real input. Each is the middle of three runs.

The tables below were measured before the parsing moved to nom. The current version now
takes 60 µs for part 1. Part 2 is unchanged.

## Part 1

| Version | Time |
|---|---|
| Current (`HashMap` by shelter mask) | 40.7 µs |
| Array by shelter mask | 32.2 µs |
| Match each room separately | 32.9 µs |

Leave it alone.

## Part 2

| Version | Time |
|---|---|
| Current (A* on sorted `Vec`s) | 179 ms |
| Same, with `rustc-hash` | 148 ms |
| `[u16; 12]` states, move table, buckets | 45.2 ms |
| Same, with a bound from pairs of rooms | 31 ms |
| `[u16; 12]` states, regions in parallel | 21.5 ms |

This is the slowest solution of the year, so it's the one worth changing. Pick the
fixed-size states with `par_iter()` over the regions.

The bound from pairs of rooms is the fastest on one thread. It needs one robot per room,
which holds for the real input, and a lot more code.
