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
| `target/release/p01` | 0.3 ± 0.1 | 0.2 | 0.3 |
| `target/release/p02` | 0.2 ± 0.0 | 0.2 | 0.3 |
| `target/release/p03` | 14.7 ± 1.1 | 14.0 | 17.8 |
| `target/release/p04` | 0.9 ± 0.3 | 0.6 | 1.8 |
| `target/release/p05` | 1.5 ± 0.2 | 1.3 | 1.9 |
| `target/release/p06` | 0.6 ± 0.1 | 0.6 | 0.8 |
| `target/release/p07` | 10.2 ± 0.3 | 9.6 | 10.8 |
| `target/release/p08` | 0.2 ± 0.0 | 0.2 | 0.3 |
| `target/release/p09` | 23.6 ± 0.4 | 23.2 | 24.4 |
| `target/release/p10` | 204.8 ± 6.8 | 198.2 | 222.2 |
| `target/release/p11` | 1.0 ± 0.1 | 0.9 | 1.2 |
| `target/release/p12` | 27.8 ± 0.3 | 27.3 | 28.2 |

### Per function (divan)

| Day | Bench | Fastest | Slowest | Median | Mean |
|:---|:---|---:|---:|---:|---:|
| p01 | parse | 19.73 µs | 29.34 µs | 21.48 µs | 21.28 µs |
| p01 | solve | 32.9 µs | 42.91 µs | 34.17 µs | 34.46 µs |
| p02 | parse | 549.8 ns | 2.348 µs | 571.8 ns | 641.3 ns |
| p02 | part1 | 3.869 µs | 10.16 µs | 3.925 µs | 4.044 µs |
| p02 | part2 | 45.52 µs | 59.85 µs | 46.81 µs | 47.16 µs |
| p03 | parse | 63.97 µs | 167.7 µs | 65.43 µs | 69.15 µs |
| p03 | part1 | 999.1 µs | 1.218 ms | 1.008 ms | 1.02 ms |
| p03 | part2 | 14.48 ms | 17 ms | 14.57 ms | 14.63 ms |
| p04 | part1 | 289.9 µs | 357.1 µs | 296.8 µs | 298.6 µs |
| p04 | part2 | 122.9 µs | 217.1 µs | 125.8 µs | 128.5 µs |
| p05 | parse | 252.8 ns | 1.47 µs | 259.8 ns | 289.4 ns |
| p05 | part1 | 4.015 µs | 8.429 µs | 4.329 µs | 4.432 µs |
| p05 | part2 | 1.161 ms | 1.414 ms | 1.251 ms | 1.256 ms |
| p06 | make_grid | 97.7 µs | 122.2 µs | 103.1 µs | 103.7 µs |
| p06 | parse | 214.6 µs | 317.4 µs | 223.3 µs | 226.2 µs |
| p06 | solve | 20.88 µs | 27.01 µs | 21.27 µs | 21.66 µs |
| p07 | parse | 179.6 µs | 273.2 µs | 188.7 µs | 192 µs |
| p07 | part1 | 25.45 µs | 45.16 µs | 25.96 µs | 26.69 µs |
| p07 | part2 | 7.825 ms | 8.87 ms | 7.946 ms | 7.974 ms |
| p08 | parse | 50.7 ns | 78.3 ns | 51.81 ns | 52.33 ns |
| p08 | part1 | 322.8 ns | 686.1 ns | 346.3 ns | 432.1 ns |
| p08 | part2 | 1.177 µs | 2.319 µs | 1.233 µs | 1.456 µs |
| p09 | parse | 21.35 µs | 50.6 µs | 21.84 µs | 23 µs |
| p09 | part1 | 1.585 ms | 1.946 ms | 1.661 ms | 1.68 ms |
| p09 | part2 | 21.18 ms | 21.79 ms | 21.39 ms | 21.4 ms |
| p10 | parse | 18.19 µs | 29.86 µs | 19.07 µs | 19.8 µs |
| p10 | part1 | 178.9 µs | 223.2 µs | 184.6 µs | 186.6 µs |
| p10 | part2 | 185.7 ms | 204.8 ms | 189.7 ms | 190.2 ms |
| p11 | parse | 25 µs | 38.78 µs | 25.75 µs | 26.49 µs |
| p11 | part1 | 157.8 ns | 1.438 µs | 160.8 ns | 179.5 ns |
| p11 | part2 | 866.8 µs | 964.3 µs | 873.8 µs | 881.1 µs |
| p12 | parse | 147.4 µs | 446.9 µs | 149.7 µs | 158.3 µs |
| p12 | part1 | 26.58 ms | 27.93 ms | 27.3 ms | 27.33 ms |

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
| 27 | 113 | 11 | 0 | 0 | src/bin/p11.rs | 24 | 175 |
| 48 | 129 | 10 | 0 | 0 | src/bin/p12.rs | 55 | 242 |
| 363 | 1081 | 92 | 0 | 0 | TOTAL | 291 | 1827 |

