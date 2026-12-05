use divan::{Bencher, black_box};

#[path = "../src/bin/p01.rs"]
#[allow(dead_code, unused_imports)]
mod p01;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p01.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p01::parse(black_box(INPUT)).unwrap()
}

#[divan::bench]
fn solve(b: Bencher) {
    let ids = p01::parse(INPUT).unwrap();
    b.bench(|| p01::solve(black_box(&ids)));
}
