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
| `target/release/p02` | 0.4 ± 0.2 | 0.3 | 0.9 |
| `target/release/p03` | 14.2 ± 0.7 | 13.6 | 16.0 |
| `target/release/p04` | 0.8 ± 0.0 | 0.7 | 0.8 |
| `target/release/p05` | 1.5 ± 0.1 | 1.4 | 1.7 |
| `target/release/p06` | 0.7 ± 0.1 | 0.6 | 0.8 |
| `target/release/p07` | 9.8 ± 0.3 | 9.4 | 10.2 |
| `target/release/p08` | 0.2 ± 0.0 | 0.2 | 0.3 |
| `target/release/p09` | 23.6 ± 1.5 | 22.9 | 27.9 |

### Per function (divan)

| Day | Bench | Fastest | Slowest | Median | Mean |
|:---|:---|---:|---:|---:|---:|
| p01 | parse | 18.6 µs | 42.63 µs | 20.44 µs | 20.78 µs |
| p01 | solve | 31.84 µs | 41.08 µs | 34.02 µs | 34.28 µs |
| p02 | parse | 516.8 ns | 1.875 µs | 534.8 ns | 555.1 ns |
| p02 | part1 | 3.841 µs | 9.715 µs | 3.859 µs | 3.956 µs |
| p02 | part2 | 42.87 µs | 54.28 µs | 46.55 µs | 46.44 µs |
| p03 | parse | 58.41 µs | 78.31 µs | 60.48 µs | 61.59 µs |
| p03 | part1 | 948.9 µs | 1.986 ms | 1.015 ms | 1.023 ms |
| p03 | part2 | 13.84 ms | 15.04 ms | 14.65 ms | 14.63 ms |
| p04 | part1 | 289 µs | 343 µs | 296.3 µs | 297.9 µs |
| p04 | part2 | 123.9 µs | 218.2 µs | 126 µs | 128.6 µs |
| p05 | parse | 227.3 ns | 345.6 ns | 239.1 ns | 241.1 ns |
| p05 | part1 | 3.804 µs | 7.563 µs | 4.057 µs | 4.109 µs |
| p05 | part2 | 1.143 ms | 1.296 ms | 1.245 ms | 1.24 ms |
| p06 | make_grid | 97.66 µs | 115.3 µs | 101.7 µs | 102.2 µs |
| p06 | parse | 217.3 µs | 243.9 µs | 221.8 µs | 222.5 µs |
| p06 | solve | 27.59 µs | 35.14 µs | 28.29 µs | 28.49 µs |
| p07 | parse | 179.7 µs | 234.7 µs | 187.1 µs | 188.7 µs |
| p07 | part1 | 24.93 µs | 72.82 µs | 25.48 µs | 26.72 µs |
| p07 | part2 | 7.751 ms | 8.463 ms | 7.876 ms | 7.9 ms |
| p08 | parse | 50.76 ns | 64.73 ns | 51.7 ns | 51.93 ns |
| p08 | part1 | 321.8 ns | 391.6 ns | 331.7 ns | 333.8 ns |
| p08 | part2 | 1.175 µs | 1.559 µs | 1.186 µs | 1.198 µs |
| p09 | parse | 21.24 µs | 41.09 µs | 23.47 µs | 24.32 µs |
| p09 | part1 | 1.584 ms | 1.805 ms | 1.65 ms | 1.652 ms |
| p09 | part2 | 19.67 ms | 21.33 ms | 21.01 ms | 20.79 ms |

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
| 240 | 696 | 61 | 0 | 0 | TOTAL | 177 | 1174 |

