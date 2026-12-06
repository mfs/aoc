use divan::{Bencher, black_box};

#[path = "../src/bin/p06.rs"]
#[allow(dead_code, unused_imports)]
mod p06;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p06.txt");

#[divan::bench]
fn parse() -> impl Sized {
    p06::parse(black_box(INPUT))
}

#[divan::bench]
fn make_grid(b: Bencher) {
    let edges = p06::parse(INPUT).unwrap();
    b.bench(|| p06::make_grid(black_box(&edges)));
}

#[divan::bench]
fn solve(b: Bencher) {
    let grid = p06::make_grid(&p06::parse(INPUT).unwrap());
    b.bench(|| p06::solve(black_box(&grid)));
}
