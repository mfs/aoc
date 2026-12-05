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
| `target/release/p01` | 0.4 ± 0.3 | 0.2 | 1.2 |
| `target/release/p02` | 0.4 ± 0.1 | 0.3 | 0.6 |
| `target/release/p03` | 14.4 ± 0.6 | 13.8 | 15.7 |
| `target/release/p04` | 1.1 ± 0.3 | 0.8 | 1.8 |

### Per function (divan)

| Day | Bench | Fastest | Slowest | Median | Mean |
|:---|:---|---:|---:|---:|---:|
| p01 | parse | 18.68 µs | 32.38 µs | 21.25 µs | 21.52 µs |
| p01 | solve | 32.27 µs | 98.5 µs | 33.76 µs | 34.84 µs |
| p02 | parse | 556.8 ns | 1.904 µs | 574.3 ns | 595.5 ns |
| p02 | part1 | 4.142 µs | 10.54 µs | 4.156 µs | 4.256 µs |
| p02 | part2 | 45.51 µs | 91.91 µs | 46.97 µs | 48.31 µs |
| p03 | parse | 63.15 µs | 87.91 µs | 64.68 µs | 65.4 µs |
| p03 | part1 | 971.8 µs | 1.183 ms | 980.7 µs | 994.6 µs |
| p03 | part2 | 13.97 ms | 18.65 ms | 14.92 ms | 14.92 ms |
| p04 | part1 | 269.5 µs | 366.4 µs | 297.1 µs | 295.3 µs |
| p04 | part2 | 122.8 µs | 216.4 µs | 126.6 µs | 130.9 µs |

## Lines of Code

| blanks | code | comments | docs | examples | label | tests | total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 18 | 25 | 0 | 0 | 0 | src/bin/p01.rs | 31 | 74 |
| 13 | 23 | 0 | 0 | 0 | src/bin/p02.rs | 15 | 51 |
| 27 | 51 | 1 | 0 | 0 | src/bin/p03.rs | 30 | 109 |
| 19 | 34 | 1 | 0 | 0 | src/bin/p04.rs | 36 | 90 |
| 77 | 133 | 2 | 0 | 0 | TOTAL | 112 | 324 |

