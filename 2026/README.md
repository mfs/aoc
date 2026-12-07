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
| `target/release/p01` | 0.3 ± 0.1 | 0.2 | 0.6 |
| `target/release/p02` | 0.2 ± 0.1 | 0.2 | 0.4 |
| `target/release/p03` | 14.6 ± 0.5 | 13.9 | 15.6 |
| `target/release/p04` | 0.8 ± 0.2 | 0.7 | 1.3 |
| `target/release/p05` | 1.5 ± 0.2 | 1.3 | 1.8 |
| `target/release/p06` | 0.7 ± 0.1 | 0.6 | 0.9 |
| `target/release/p07` | 9.9 ± 0.4 | 9.3 | 10.5 |

### Per function (divan)

| Day | Bench | Fastest | Slowest | Median | Mean |
|:---|:---|---:|---:|---:|---:|
| p01 | parse | 18.86 µs | 25.49 µs | 20.58 µs | 20.56 µs |
| p01 | solve | 32.65 µs | 40.91 µs | 33.84 µs | 34.05 µs |
| p02 | parse | 556.8 ns | 1.867 µs | 579.8 ns | 603.3 ns |
| p02 | part1 | 3.656 µs | 9.96 µs | 3.784 µs | 3.925 µs |
| p02 | part2 | 45.99 µs | 82.01 µs | 47.39 µs | 48.19 µs |
| p03 | parse | 64.84 µs | 138.4 µs | 67.44 µs | 73.39 µs |
| p03 | part1 | 982 µs | 1.644 ms | 992.9 µs | 1.053 ms |
| p03 | part2 | 13.7 ms | 14.9 ms | 14.42 ms | 14.35 ms |
| p04 | part1 | 266.8 µs | 341.5 µs | 292.5 µs | 290.2 µs |
| p04 | part2 | 123.3 µs | 206.5 µs | 126.1 µs | 128.5 µs |
| p05 | parse | 218.5 ns | 268 ns | 228.4 ns | 228.9 ns |
| p05 | part1 | 3.677 µs | 7.793 µs | 4.078 µs | 4.161 µs |
| p05 | part2 | 1.151 ms | 1.521 ms | 1.248 ms | 1.253 ms |
| p06 | make_grid | 95.83 µs | 148.7 µs | 103.2 µs | 103.8 µs |
| p06 | parse | 202.3 µs | 301.8 µs | 219.7 µs | 219.8 µs |
| p06 | solve | 22.33 µs | 39.66 µs | 22.93 µs | 24.08 µs |
| p07 | parse | 168.4 µs | 218.6 µs | 182.4 µs | 182.8 µs |
| p07 | part1 | 24.82 µs | 45.49 µs | 25.52 µs | 26.24 µs |
| p07 | part2 | 7.465 ms | 8.506 ms | 7.847 ms | 7.871 ms |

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
| 176 | 478 | 35 | 0 | 0 | TOTAL | 144 | 833 |

