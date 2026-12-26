# Day 5 performance notes

These are options we measured and didn't apply. Median times on a 14-core Mac, release
build, real input. Each is the middle of three runs.

## Part 1

| Version | Time |
|---|---|
| Current (`HashSet`, strings) | 9.75 µs |
| Expand only the new numbers | 8.62 µs |
| Integer digits, sort and dedup | 2.67 µs |

Leave it alone.

## Part 2

| Version | Time |
|---|---|
| Current (`HashSet`, strings) | 2.79 ms |
| 10,000 flags, strings | 2.43 ms |
| 10,000 flags, strings, rayon | 1.8 ms |
| 10,000 flags, integer digits | 620 µs |

Pick the flags with integer digits. Every display is below 10,000, so it can be an index.
Append, swap and octal can all be done with arithmetic. The flags alone save little, so
most of the time goes on building strings.
