use divan::{Bencher, black_box};

#[path = "../src/bin/p12.rs"]
#[allow(dead_code, unused_imports)]
mod p12;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p12.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p12::parse(black_box(INPUT))
}

#[divan::bench]
fn part1(b: Bencher) {
    let rooms = p12::parse(INPUT);
    b.bench(|| p12::part1(black_box(&rooms), black_box(8)));
}
