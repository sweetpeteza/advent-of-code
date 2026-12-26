# Day 1 performance notes

The solution still uses a `HashMap`. These are options we measured and didn't apply.

The tables below were measured before the parsing moved to nom. The current version now
takes 51 µs on the real input.

Median times for part 1 on a 14-core Mac, release build. The input is 1,988 lines;
the 1000x column is the same input repeated.

| Version | Input | 1000x input |
|---|---|---|
| Current (`HashMap` + `fold_ok`) | 83 µs | 55 ms |
| `HashMap` + rayon | 666 µs | 34 ms |
| Sort, then `dedup_with_count` | 58 µs | 61 ms |
| Array of counts | 23 µs | 25 ms |
| Array + parsing bytes | 5 µs | 2.7 ms |
| Array + bytes + rayon | 5.6 µs | 1.9 ms |

- Parallelism doesn't pay at this size. Splitting and merging cost more than the counting.
- Ids are all 3 digits, so `counts[id] += 1` on a `[u32; 1000]` replaces hashing. This is
  the one to pick if we optimise: it keeps `lines()` and `parse()`.
- The bytes version reads 4-byte chunks (3 digits and a newline). It breaks on any other
  line format, including the single-digit ids in the tests.
- Don't pass the array through `fold`. That copied 4 KB per line and ran about 5x slower
  than the `HashMap`. Mutate it in a loop or `for_each`.

The array version, for part 1:

```rust
let mut counts = [0u32; 1000];
for line in input.lines() {
    counts[line.parse::<usize>().into_diagnostic()?] += 1;
}
```

Skip ids with a count of 0 before picking, or part 2 will choose ids that never appear.
