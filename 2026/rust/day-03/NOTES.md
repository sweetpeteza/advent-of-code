# Day 3 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build. The input is 141 x 141 with 1,688 trees. The larger map is the same one tiled
2 x 2, which gives 4x the trees and 16x the pairs.

The tables below were measured before the parsing moved to nom. The current version now
takes 132 µs for part 1 on the real input. Part 2 is unchanged.

## Part 1

| Version | Input | Tiled 2 x 2 |
|---|---|---|
| Current (tree pairs in each row) | 82 µs | 1.1 ms |
| Rows as bitsets | 195 µs | 0.8 ms |

Leave it alone. The bitset only wins on the larger map. It used 320-bit rows to fit both
maps, so rows sized for the real input would do better than this.

## Part 2

| Version | Input | Tiled 2 x 2 |
|---|---|---|
| Current (`HashSet` of trees) | 30.9 ms | 513 ms |
| `HashSet` with a faster hasher (`rustc-hash`) | 25.0 ms | 420 ms |
| Grid lookup, later trees only | 2.5 ms | 33 ms |
| Rows as bitsets | 4.6 ms | 36 ms |
| Grid lookup + rayon | 0.7 ms | 3.4 ms |
| Bitsets + rayon | 0.7 ms | 4.0 ms |

- Pick the grid lookup. It swaps the `HashSet` for a `Vec<bool>` indexed by
  `y * width + x`, with a bounds check.
- It also skips half the pairs. Trees listed in reading order never have a later tree
  above them, so only later trees can satisfy `dy >= 0`.
- Changing only the hasher isn't worth a dependency.

## Parallelism

This is the first day it helps on the real input: about 4x on top of the grid lookup, and
10x on the larger map. Each tree's pairs can be checked independently and the counts added,
so it's `into_par_iter()` over the first tree.
