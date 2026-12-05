use divan::black_box;

#[path = "../src/bin/p04.rs"]
#[allow(dead_code, unused_imports)]
mod p04;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../input/p04.txt");

#[divan::bench]
fn part1() -> usize {
    p04::part1(black_box(INPUT))
}

#[divan::bench]
fn part2() -> usize {
    p04::part2(black_box(INPUT))
}
