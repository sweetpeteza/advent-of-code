# Day 12 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build, real input. Each is the middle of three runs.

The alternatives have their own parsers with fewer checks, so part of each gain comes from that.

| Version | Time |
|---|---|
| Current (`BTreeMap`, search at every level) | 56.7 ms |
| Tables in a `Vec` by room number | 52.1 ms |
| Same, room types in parallel | 7.12 ms |
| Find each route once, then add | 660 µs |

- Pick the single search for this input. Two sides of a room never have more than one route
  between them, so the route is the same at every level and a level is only additions.
- It would be wrong for a room with two competing routes. The version we timed panics if
  it finds one.
- To stay general, keep the search and use rayon over the room types.
- The two fastest versions varied by about 1.5x between runs.
