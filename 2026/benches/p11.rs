use divan::{Bencher, black_box};

#[path = "../src/bin/p11.rs"]
#[allow(dead_code, unused_imports)]
mod p11;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p11.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p11::parse(black_box(INPUT)).unwrap()
}

#[divan::bench]
fn part1(b: Bencher) {
    let instructions = p11::parse(INPUT).unwrap();
    b.bench(|| p11::part1(black_box(2026), black_box(&instructions)));
}

#[divan::bench]
fn part2(b: Bencher) {
    let instructions = p11::parse(INPUT).unwrap();
    b.bench(|| p11::part2(black_box(&instructions)));
}
