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
| `target/release/p01` | 0.3 ± 0.1 | 0.2 | 0.4 |
| `target/release/p02` | 0.3 ± 0.0 | 0.2 | 0.4 |
| `target/release/p03` | 16.5 ± 5.1 | 13.4 | 30.2 |
| `target/release/p04` | 1.0 ± 0.3 | 0.7 | 1.6 |
| `target/release/p05` | 1.5 ± 0.1 | 1.4 | 1.8 |
| `target/release/p06` | 0.7 ± 0.1 | 0.6 | 0.9 |

### Per function (divan)

| Day | Bench | Fastest | Slowest | Median | Mean |
|:---|:---|---:|---:|---:|---:|
| p01 | parse | 18.56 µs | 33.83 µs | 20.38 µs | 20.94 µs |
| p01 | solve | 32.61 µs | 42.7 µs | 34.02 µs | 34.53 µs |
| p02 | parse | 557.8 ns | 1.461 µs | 572.8 ns | 589.6 ns |
| p02 | part1 | 3.617 µs | 10.06 µs | 4.135 µs | 4.164 µs |
| p02 | part2 | 42.9 µs | 59.92 µs | 46.25 µs | 46.26 µs |
| p03 | parse | 58.14 µs | 80.24 µs | 60.21 µs | 61.17 µs |
| p03 | part1 | 955.9 µs | 1.594 ms | 965.6 µs | 1.021 ms |
| p03 | part2 | 13.86 ms | 15.72 ms | 14.96 ms | 14.91 ms |
| p04 | part1 | 270.5 µs | 336.5 µs | 282.5 µs | 284.9 µs |
| p04 | part2 | 114.9 µs | 215.7 µs | 117.5 µs | 121.6 µs |
| p05 | parse | 235.6 ns | 539.8 ns | 253.9 ns | 258.1 ns |
| p05 | part1 | 4.107 µs | 8.026 µs | 4.467 µs | 4.518 µs |
| p05 | part2 | 1.141 ms | 1.318 ms | 1.188 ms | 1.201 ms |
| p06 | make_grid | 99.18 µs | 120.4 µs | 102 µs | 102.5 µs |
| p06 | parse | 215.3 µs | 241.8 µs | 220.3 µs | 221.1 µs |
| p06 | solve | 23.95 µs | 29.62 µs | 24.2 µs | 24.36 µs |

## Lines of Code

| blanks | code | comments | docs | examples | label | tests | total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 18 | 25 | 0 | 0 | 0 | src/bin/p01.rs | 31 | 74 |
| 13 | 23 | 0 | 0 | 0 | src/bin/p02.rs | 15 | 51 |
| 27 | 51 | 1 | 0 | 0 | src/bin/p03.rs | 30 | 109 |
| 19 | 34 | 1 | 0 | 0 | src/bin/p04.rs | 36 | 90 |
| 26 | 95 | 3 | 0 | 0 | src/bin/p05.rs | 12 | 136 |
| 30 | 93 | 9 | 0 | 0 | src/bin/p06.rs | 0 | 132 |
| 133 | 321 | 14 | 0 | 0 | TOTAL | 124 | 592 |

