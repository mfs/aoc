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
| `target/release/p02` | 0.3 ± 0.1 | 0.2 | 0.5 |
| `target/release/p03` | 14.3 ± 0.6 | 13.5 | 15.0 |
| `target/release/p04` | 0.7 ± 0.1 | 0.7 | 0.8 |
| `target/release/p05` | 1.7 ± 0.4 | 1.4 | 2.6 |
| `target/release/p06` | 0.7 ± 0.1 | 0.6 | 0.8 |
| `target/release/p07` | 9.8 ± 0.3 | 9.5 | 10.4 |
| `target/release/p08` | 0.3 ± 0.1 | 0.2 | 0.4 |
| `target/release/p09` | 23.0 ± 0.6 | 22.2 | 24.4 |
| `target/release/p10` | 198.7 ± 10.8 | 186.4 | 218.2 |
| `target/release/p11` | 1.1 ± 0.1 | 1.0 | 1.3 |

### Per function (divan)

| Day | Bench | Fastest | Slowest | Median | Mean |
|:---|:---|---:|---:|---:|---:|
| p01 | parse | 19.36 µs | 23.21 µs | 20.79 µs | 20.76 µs |
| p01 | solve | 32.21 µs | 41.49 µs | 33.78 µs | 33.99 µs |
| p02 | parse | 584.8 ns | 1.874 µs | 605.8 ns | 626.1 ns |
| p02 | part1 | 3.917 µs | 11.47 µs | 4.073 µs | 4.308 µs |
| p02 | part2 | 42.86 µs | 63.92 µs | 49.32 µs | 49.98 µs |
| p03 | parse | 58.76 µs | 109.6 µs | 61.41 µs | 66.89 µs |
| p03 | part1 | 910.1 µs | 994.1 µs | 924.2 µs | 935.2 µs |
| p03 | part2 | 13.22 ms | 19.8 ms | 14.79 ms | 14.58 ms |
| p04 | part1 | 270.2 µs | 372.1 µs | 277.4 µs | 281.1 µs |
| p04 | part2 | 113.7 µs | 193.7 µs | 116.5 µs | 120 µs |
| p05 | parse | 234.8 ns | 1.563 µs | 246.3 ns | 274.2 ns |
| p05 | part1 | 3.693 µs | 8.175 µs | 4.105 µs | 4.142 µs |
| p05 | part2 | 1.145 ms | 1.272 ms | 1.166 ms | 1.175 ms |
| p06 | make_grid | 92.12 µs | 108.4 µs | 95.5 µs | 96.3 µs |
| p06 | parse | 202.6 µs | 237.9 µs | 209.1 µs | 210.6 µs |
| p06 | solve | 5.498 µs | 9.162 µs | 5.657 µs | 5.718 µs |
| p07 | parse | 162.8 µs | 234.4 µs | 175.6 µs | 177 µs |
| p07 | part1 | 23.04 µs | 42.16 µs | 23.63 µs | 24.56 µs |
| p07 | part2 | 7.272 ms | 9.407 ms | 7.357 ms | 7.477 ms |
| p08 | parse | 45.27 ns | 59.46 ns | 46.24 ns | 46.51 ns |
| p08 | part1 | 289.1 ns | 355.3 ns | 308.8 ns | 311.5 ns |
| p08 | part2 | 1.046 µs | 2.231 µs | 1.102 µs | 1.108 µs |
| p09 | parse | 19.81 µs | 44.66 µs | 21.89 µs | 22.24 µs |
| p09 | part1 | 1.485 ms | 1.623 ms | 1.539 ms | 1.541 ms |
| p09 | part2 | 18.66 ms | 22.58 ms | 19.64 ms | 19.85 ms |
| p10 | parse | 17.14 µs | 26.55 µs | 17.59 µs | 18.38 µs |
| p10 | part1 | 164.9 µs | 205.5 µs | 168.7 µs | 170.4 µs |
| p10 | part2 | 167.3 ms | 190.5 ms | 173.7 ms | 174.1 ms |
| p11 | parse | 25.85 µs | 39.57 µs | 26.56 µs | 27.06 µs |
| p11 | part1 | 194.8 ns | 1.701 µs | 195.8 ns | 218.6 ns |
| p11 | part2 | 781 µs | 865.9 µs | 836.6 µs | 819.2 µs |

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
| 27 | 113 | 12 | 0 | 0 | src/bin/p11.rs | 24 | 176 |
| 315 | 952 | 83 | 0 | 0 | TOTAL | 236 | 1586 |

