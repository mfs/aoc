use divan::{Bencher, black_box};

#[path = "../src/bin/p07.rs"]
#[allow(dead_code, unused_imports)]
mod p07;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p07.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p07::parse(black_box(INPUT))
}

#[divan::bench]
fn part1(b: Bencher) {
    let instructions = p07::parse(INPUT).unwrap();
    b.bench(|| p07::part1(black_box(&instructions)));
}

#[divan::bench]
fn part2(b: Bencher) {
    let instructions = p07::parse(INPUT).unwrap();
    b.bench(|| p07::part2(black_box(&instructions)));
}
