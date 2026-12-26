# Day 2 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build. The input is 1,002 letters; the 1000x column is the same input repeated.

The tables below were measured before the parsing moved to nom. The current version now
takes 20 µs for part 1 and 78 µs for part 2 on the real input.

## Part 1

| Version | Input | 1000x input |
|---|---|---|
| Current (`chars` + `str::find` + `tuple_windows`) | 10.3 µs | 10.6 ms |
| Bytes + `match` for the position | 1.4 µs | 1.6 ms |
| Bytes + lookup table, no validation | 0.37 µs | 0.36 ms |
| Lookup table + rayon | 0.38 µs | 0.09 ms |

- `WAYPOINTS.find(colour)` searches a string for every letter. A `match` on the byte
  replaces it and still rejects unknown colours. This is the one to pick.
- The lookup table treats an unknown letter as red, so it needs a separate check.

## Part 2

| Version | Input | 1000x input |
|---|---|---|
| Current (`sorted_by_key`, then part 1) | 65 µs | 65 ms |
| `sorted_by_cached_key`, then part 1 | 36 µs | 62 ms |
| Sort positions as numbers | 4.3 µs | 4.2 ms |
| Count each colour, no sort | 1.2-1.5 µs | 1.3-1.4 ms |
| Count + rayon | 1.3-1.4 µs | 0.2 ms |

- `sorted_by_key` recalculates the key, a string search, on every comparison.
- Sorting isn't needed. Only the number of each colour matters: the first move to a colour
  costs its distance, and every repeat costs 6. This is the one to pick.

```rust
// counts and positions follow "roygbv"
let (_, total) = [0, 5, 4, 3, 2, 1]
    .into_iter()
    .filter(|&to| counts[to] > 0)
    .fold((0, 0), |(from, total), to| {
        (to, total + distance(from, to) + 6 * (counts[to] - 1))
    });
```

## Parallelism

It doesn't help at this size: the input fits in one 16 KB chunk, so the rayon versions
had nothing to split. At about 1M letters it was 4x faster in part 1 and 7x in part 2.
Each hop needs only two neighbouring letters, and counts can be added, so both split cleanly.
