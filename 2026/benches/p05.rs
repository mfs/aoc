use divan::{Bencher, black_box};

#[path = "../src/bin/p05.rs"]
#[allow(dead_code, unused_imports)]
mod p05;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p05.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p05::parse(black_box(INPUT))
}

#[divan::bench]
fn part1(b: Bencher) {
    let buttons = p05::parse(INPUT).unwrap();
    b.bench(|| p05::part1(black_box(&buttons)));
}

#[divan::bench]
fn part2(b: Bencher) {
    let buttons = p05::parse(INPUT).unwrap();
    b.bench(|| p05::part2(black_box(&buttons)));
}
