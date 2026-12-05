use divan::{Bencher, black_box};

#[path = "../src/bin/p03.rs"]
#[allow(dead_code, unused_imports)]
mod p03;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p03.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p03::parse(black_box(INPUT))
}

#[divan::bench]
fn part1(b: Bencher) {
    let (trees, w, h) = p03::parse(INPUT);
    b.bench(|| p03::part1(black_box(&trees), w, h));
}

#[divan::bench]
fn part2(b: Bencher) {
    let (trees, _, _) = p03::parse(INPUT);
    b.bench(|| p03::part2(black_box(&trees)));
}
