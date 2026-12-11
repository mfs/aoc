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
| `target/release/p02` | 0.3 ± 0.1 | 0.2 | 0.4 |
| `target/release/p03` | 14.6 ± 0.7 | 13.5 | 16.2 |
| `target/release/p04` | 1.0 ± 0.3 | 0.8 | 1.5 |
| `target/release/p05` | 1.5 ± 0.2 | 1.3 | 1.8 |
| `target/release/p06` | 0.8 ± 0.1 | 0.6 | 1.1 |
| `target/release/p07` | 9.5 ± 0.3 | 9.0 | 9.9 |
| `target/release/p08` | 0.2 ± 0.0 | 0.2 | 0.3 |
| `target/release/p09` | 23.2 ± 0.3 | 22.7 | 23.7 |
| `target/release/p10` | 191.8 ± 2.0 | 188.8 | 195.1 |

### Per function (divan)

| Day | Bench | Fastest | Slowest | Median | Mean |
|:---|:---|---:|---:|---:|---:|
| p01 | parse | 18.58 µs | 43.59 µs | 20.68 µs | 21.04 µs |
| p01 | solve | 32.29 µs | 44.6 µs | 34.41 µs | 34.86 µs |
| p02 | parse | 556.8 ns | 1.811 µs | 571.8 ns | 593.2 ns |
| p02 | part1 | 4.072 µs | 11.15 µs | 4.089 µs | 4.5 µs |
| p02 | part2 | 45.67 µs | 84.08 µs | 46.81 µs | 48.24 µs |
| p03 | parse | 63.3 µs | 105.6 µs | 65.03 µs | 68.25 µs |
| p03 | part1 | 1.002 ms | 1.709 ms | 1.009 ms | 1.037 ms |
| p03 | part2 | 13.61 ms | 16.31 ms | 14.58 ms | 14.54 ms |
| p04 | part1 | 266.5 µs | 325 µs | 274.6 µs | 280 µs |
| p04 | part2 | 121.7 µs | 215.8 µs | 124.8 µs | 127 µs |
| p05 | parse | 220.8 ns | 1.178 µs | 238.8 ns | 263.7 ns |
| p05 | part1 | 3.656 µs | 7.856 µs | 3.985 µs | 4.044 µs |
| p05 | part2 | 1.147 ms | 1.651 ms | 1.18 ms | 1.201 ms |
| p06 | make_grid | 92.49 µs | 191 µs | 101.3 µs | 101.5 µs |
| p06 | parse | 202.8 µs | 344.4 µs | 222 µs | 223.2 µs |
| p06 | solve | 5.488 µs | 9.421 µs | 5.63 µs | 5.707 µs |
| p07 | parse | 170.2 µs | 337.7 µs | 187.3 µs | 189.6 µs |
| p07 | part1 | 24.89 µs | 44.6 µs | 25.53 µs | 26.41 µs |
| p07 | part2 | 7.311 ms | 8.507 ms | 7.861 ms | 7.827 ms |
| p08 | parse | 48.33 ns | 63.7 ns | 49.09 ns | 49.39 ns |
| p08 | part1 | 298.3 ns | 364.6 ns | 307.4 ns | 310.7 ns |
| p08 | part2 | 1.096 µs | 1.581 µs | 1.106 µs | 1.117 µs |
| p09 | parse | 20.37 µs | 42.58 µs | 22.26 µs | 22.85 µs |
| p09 | part1 | 1.484 ms | 1.701 ms | 1.552 ms | 1.574 ms |
| p09 | part2 | 19.6 ms | 21.1 ms | 20.89 ms | 20.69 ms |
| p10 | parse | 19.04 µs | 28.32 µs | 20 µs | 20.55 µs |
| p10 | part1 | 177.5 µs | 216.2 µs | 182.1 µs | 183.2 µs |
| p10 | part2 | 171.8 ms | 201.6 ms | 179.8 ms | 180.2 ms |

## Lines of Code

| blanks | code | comments | docs | examples | label | tests | total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 18 | 25 | 0 | 0 | 0 | src/bin/p01.rs | 31 | 74 |
| 13 | 23 | 0 | 0 | 0 | src/bin/p02.rs | 15 | 51 |
| 27 | 51 | 1 | 0 | 0 | src/bin/p03.rs | 30 | 109 |
| 19 | 34 | 1 | 0 | 0 | src/bin/p04.rs | 36 | 90 |
| 26 | 95 | 3 | 0 | 0 | src/bin/p05.rs | 12 | 136 |
| 30 | 93 | 8 | 0 | 0 | src/bin/p06.rs | 0 | 131 |
| 43 | 157 | 22 | 0 | 0 | src/bin/p07.rs | 20 | 242 |
| 23 | 49 | 10 | 0 | 0 | src/bin/p08.rs | 15 | 97 |
| 41 | 169 | 16 | 0 | 0 | src/bin/p09.rs | 18 | 244 |
| 48 | 143 | 10 | 0 | 0 | src/bin/p10.rs | 35 | 236 |
| 288 | 839 | 71 | 0 | 0 | TOTAL | 212 | 1410 |

