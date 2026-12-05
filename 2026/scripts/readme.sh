#!/bin/bash

cargo build --release

cat > README.md <<EOF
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
- [rayon](https://crates.io/crates/rayon) (used for the first time last year. \`par_iter\` ftw!)
- [num](https://crates.io/crates/num) (if big ints are required)
- [rustworkx-core](https://crates.io/crates/rustworkx-core) (used once in a previous year)

## Benchmarks

### Whole program (hyperfine)

EOF

TARGETS=$(basename -a target/release/p??)

DAYS=${TARGETS//$'\n'/,}

hyperfine -u millisecond -w 3 -r 10 -L day ${DAYS} "target/release/{day}" --export-markdown hf.md
cat hf.md | sed 's/[^|]*|$//g' >> README.md
rm hf.md
echo >> README.md

echo "### Per function (divan)" >> README.md
echo >> README.md
scripts/bench-md.sh >> README.md
echo >> README.md

echo "## Lines of Code" >> README.md
echo >> README.md
rustloc --exclude "benches/**" --exclude src/bin/template.rs --by-file --output csv | mlr --icsv --omd >> README.md
echo >> README.md
