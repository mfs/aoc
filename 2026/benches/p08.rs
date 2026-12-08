use divan::{Bencher, black_box};

#[path = "../src/bin/p08.rs"]
#[allow(dead_code, unused_imports)]
mod p08;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p08.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p08::parse(black_box(INPUT))
}

#[divan::bench]
fn part1(b: Bencher) {
    let sp = p08::parse(INPUT).unwrap();
    b.bench(|| p08::part1(black_box(&sp)));
}

#[divan::bench]
fn part2(b: Bencher) {
    let sp = p08::parse(INPUT).unwrap();
    b.bench(|| p08::part2(black_box(&sp)));
}
