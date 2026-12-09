use divan::{Bencher, black_box};

#[path = "../src/bin/p09.rs"]
#[allow(dead_code, unused_imports)]
mod p09;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p09.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p09::parse(black_box(INPUT))
}

#[divan::bench]
fn part1(b: Bencher) {
    let grid = p09::parse(INPUT);
    b.bench(|| p09::part1(black_box(&grid)));
}

#[divan::bench]
fn part2(b: Bencher) {
    let grid = p09::parse(INPUT);
    b.bench(|| p09::part2(black_box(&grid)));
}
