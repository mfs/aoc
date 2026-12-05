# Advent of Code 2026

These are my solutions for the 2026 Advent of Code (AoC). They are written in Rust. Goals are
readable code, clean algorithms and decent runtimes.

## Hardware

It doesn't take anything special hardware wise to solve AoC problems. From the website:

> every problem has a solution that completes in at most 15 seconds on ten-year-old hardware

Hardware I'm using:

- **Processor:** Intel Core i5-12500
- **Total Cores:** 6
- **Total Threads:** 12
- **RAM:** 80G

## Libraries

I tend to rely on minimal external libraries though do have a few standard ones I use.

- [divan](https://crates.io/crates/divan/) (benchmarking)
- [regex](https://crates.io/crates/regex)
- [itertools](https://crates.io/crates/itertools)
- [phf](https://crates.io/crates/phf) (perfect hash functions for static data)
- [rayon](https://crates.io/crates/rayon) (used for the first time last year. `par_iter` ftw!)
- [num](https://crates.io/crates/num) (if big ints are required)
- [rustworkx-core](https://crates.io/crates/rustworkx-core) (used once in a previous year)

## Benchmarks

### Whole program (hyperfine)

| Command | Mean [ms] | Min [ms] | Max [ms] |
|:---|---:|---:|---:|
| `target/release/p01` | 0.9 ± 0.3 | 0.5 | 1.3 |
| `target/release/p02` | 0.9 ± 0.3 | 0.5 | 1.4 |
| `target/release/p03` | 14.7 ± 1.6 | 13.6 | 18.7 |
| `target/release/p04` | 0.8 ± 0.1 | 0.7 | 1.0 |
| `target/release/p05` | 1.5 ± 0.1 | 1.4 | 1.8 |

### Per function (divan)

| Day | Bench | Fastest | Slowest | Median | Mean |
|:---|:---|---:|---:|---:|---:|
| p01 | parse | 18.4 µs | 24.4 µs | 19.34 µs | 19.64 µs |
| p01 | solve | 33.22 µs | 78.43 µs | 34.65 µs | 35.25 µs |
| p02 | parse | 556.8 ns | 2.157 µs | 574.8 ns | 597 ns |
| p02 | part1 | 3.817 µs | 10.4 µs | 3.849 µs | 4.043 µs |
| p02 | part2 | 45.6 µs | 59.15 µs | 46.71 µs | 47.44 µs |
| p03 | parse | 63.77 µs | 98.78 µs | 65.43 µs | 67.86 µs |
| p03 | part1 | 1.028 ms | 1.67 ms | 1.048 ms | 1.092 ms |
| p03 | part2 | 14.64 ms | 15.39 ms | 14.78 ms | 14.8 ms |
| p04 | part1 | 274 µs | 338.5 µs | 294.5 µs | 295.3 µs |
| p04 | part2 | 114.5 µs | 212.1 µs | 125.2 µs | 125.5 µs |
| p05 | parse | 250.8 ns | 1.29 µs | 260.8 ns | 287.3 ns |
| p05 | part1 | 3.87 µs | 8.013 µs | 4.288 µs | 4.371 µs |
| p05 | part2 | 1.161 ms | 1.287 ms | 1.247 ms | 1.248 ms |

## Lines of Code

| blanks | code | comments | docs | examples | label | tests | total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 18 | 25 | 0 | 0 | 0 | src/bin/p01.rs | 31 | 74 |
| 13 | 23 | 0 | 0 | 0 | src/bin/p02.rs | 15 | 51 |
| 27 | 51 | 1 | 0 | 0 | src/bin/p03.rs | 30 | 109 |
| 19 | 34 | 1 | 0 | 0 | src/bin/p04.rs | 36 | 90 |
| 26 | 95 | 0 | 3 | 0 | src/bin/p05.rs | 12 | 136 |
| 103 | 228 | 2 | 3 | 0 | TOTAL | 124 | 460 |

