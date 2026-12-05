use divan::{Bencher, black_box};

#[path = "../src/bin/p02.rs"]
#[allow(dead_code, unused_imports)]
mod p02;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p02.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p02::parse(black_box(INPUT))
}

#[divan::bench]
fn part1(b: Bencher) {
    let program = p02::parse(INPUT);
    b.bench(|| p02::part1(black_box(&program)));
}

#[divan::bench]
fn part2(b: Bencher) {
    let program = p02::parse(INPUT);
    b.bench(|| p02::part2(black_box(&program)));
}
