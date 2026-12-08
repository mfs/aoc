type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

type SP = (String, u64, u64);

fn main() -> Result<()> {
    let input = include_str!("../../input/p08.txt");

    let sp = parse(input)?;

    println!("Part 1: {}", part1(&sp));
    println!("Part 2: {}", part2(&sp));

    Ok(())
}

pub fn parse(input: &str) -> Result<SP> {
    let mut seed = "".into();
    let mut start = 0;
    let mut length = 0;

    for line in input.lines() {
        if let Some(s) = line.strip_prefix("Seed: ") {
            seed = s.into();
        } else if let Some(s) = line.strip_prefix("Password start: ") {
            start = s.parse()?;
        } else if let Some(s) = line.strip_prefix("Password length: ") {
            length = s.parse()?;
        }
    }

    Ok((seed, start, length))
}

pub fn part1(sp: &SP) -> String {
  solve(sp, 0)
}

pub fn part2(sp: &SP) -> String {
    const OFFSET: u64 = 100000000000000;

    solve(sp, OFFSET)
}

fn solve(sp: &SP, offset: u64) -> String {
    let seed: Vec<_> = sp.0.chars().collect();
    let start = sp.1 + offset;
    let length = sp.2;

    // start is 1-based
    (start - 1..start - 1 + length)
        .map(|i| char_at(&seed, i) as char)
        .collect()
}

// Step s appends s+1 chars, so the total appended before step s is
// 1 + 2 + ... + s = s(s+1)/2, the s-th triangular number T(s). Finding which
// step produced an index means inverting T: s = floor((sqrt(8m + 1) - 1) / 2).
// reference: https://en.wikipedia.org/wiki/Triangular_number
fn char_at(seed: &[char], mut i: u64) -> char {
    let n = seed.len() as u64;
    // indices below n are in the original seed
    while i >= n {
        let m = i - n; // offset into the generated part of the string.

        // largest s with s(s+1)/2 <= m
        // i.e. the step whose appended block contains index i, see Triangular roots on wiki page
        let s = ((8 * m + 1).isqrt() - 1) / 2;

        // position of i within that step's block of s+1 chars (0..=s)
        let j = m - s * (s + 1) / 2;

        // the block is p[s..=2s] reversed, so block[j] came from p[2s - j]
        i = 2 * s - j;
    }

    seed[i as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        let input = "\
Seed: abcde
Password start: 60
Password length: 8";

        let sp = parse(input)?;

        assert_eq!(part1(&sp), "dceacbed");
        assert_eq!(part2(&sp), "edebcaac");

        Ok(())
    }
}
