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
| `target/release/p01` | 0.3 ± 0.1 | 0.2 | 0.5 |
| `target/release/p02` | 0.4 ± 0.1 | 0.3 | 0.6 |
| `target/release/p03` | 14.3 ± 0.5 | 13.1 | 15.0 |
| `target/release/p04` | 0.8 ± 0.1 | 0.7 | 1.0 |
| `target/release/p05` | 1.6 ± 0.3 | 1.4 | 2.3 |
| `target/release/p06` | 0.7 ± 0.1 | 0.6 | 1.0 |
| `target/release/p07` | 9.8 ± 0.3 | 9.4 | 10.3 |
| `target/release/p08` | 0.3 ± 0.1 | 0.2 | 0.5 |

### Per function (divan)

| Day | Bench | Fastest | Slowest | Median | Mean |
|:---|:---|---:|---:|---:|---:|
| p01 | parse | 18.98 µs | 24.02 µs | 21.18 µs | 20.94 µs |
| p01 | solve | 31.87 µs | 65.36 µs | 34.11 µs | 35.72 µs |
| p02 | parse | 556.8 ns | 2.567 µs | 575.8 ns | 613.7 ns |
| p02 | part1 | 4.066 µs | 10.09 µs | 4.093 µs | 4.185 µs |
| p02 | part2 | 45.33 µs | 84.67 µs | 46.39 µs | 47.06 µs |
| p03 | parse | 63.03 µs | 96.64 µs | 64.43 µs | 65.48 µs |
| p03 | part1 | 968.6 µs | 1.13 ms | 977.1 µs | 985.5 µs |
| p03 | part2 | 14.19 ms | 15.25 ms | 14.51 ms | 14.52 ms |
| p04 | part1 | 273.7 µs | 407.8 µs | 298.3 µs | 302.2 µs |
| p04 | part2 | 123.1 µs | 211.4 µs | 125.2 µs | 128.8 µs |
| p05 | parse | 240.8 ns | 1.268 µs | 260.8 ns | 287.9 ns |
| p05 | part1 | 4.144 µs | 8.151 µs | 4.483 µs | 4.531 µs |
| p05 | part2 | 1.229 ms | 1.353 ms | 1.247 ms | 1.255 ms |
| p06 | make_grid | 98.14 µs | 112.2 µs | 101.6 µs | 102.1 µs |
| p06 | parse | 217.2 µs | 242 µs | 221.6 µs | 222.6 µs |
| p06 | solve | 5.852 µs | 9.248 µs | 6.035 µs | 6.088 µs |
| p07 | parse | 180.7 µs | 245.5 µs | 187.3 µs | 188.5 µs |
| p07 | part1 | 24.79 µs | 45.38 µs | 25.48 µs | 26.6 µs |
| p07 | part2 | 7.784 ms | 8.51 ms | 7.844 ms | 7.887 ms |
| p08 | parse | 50.64 ns | 63.58 ns | 51.86 ns | 52.15 ns |
| p08 | part1 | 325.1 ns | 500.1 ns | 342.1 ns | 366.1 ns |
| p08 | part2 | 1.178 µs | 1.654 µs | 1.187 µs | 1.2 µs |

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
| 199 | 527 | 45 | 0 | 0 | TOTAL | 159 | 930 |

