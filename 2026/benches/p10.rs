use divan::{Bencher, black_box};

#[path = "../src/bin/p10.rs"]
#[allow(dead_code, unused_imports)]
mod p10;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p10.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p10::parse(black_box(INPUT))
}

#[divan::bench]
fn part1(b: Bencher) {
    let regions = p10::parse(INPUT);
    b.bench(|| p10::part1(black_box(&regions)));
}

#[divan::bench]
fn part2(b: Bencher) {
    let regions = p10::parse(INPUT);
    b.bench(|| p10::part2(black_box(&regions)));
}
