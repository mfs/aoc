type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

fn main() -> Result<()> {
    let input = include_str!("../../input/p02.txt");

    let program = parse(input);

    println!("Part 1: {}", part1(&program));
    println!("Part 2: {}", part2(&program));

    Ok(())
}

pub fn parse(input: &str) -> Vec<char> {
    input.trim().chars().collect()
}

pub fn part1(program: &[char]) -> usize {
    let mut waypoints = "roygbv".chars().cycle().skip(1);

    program
        .into_iter()
        .map(|r| waypoints.position(|w| w == *r).unwrap() + 1)
        .sum()
}

pub fn part2(program: &[char]) -> usize {
    let mut program = program.to_vec();

    program.sort_unstable_by_key(|&c| "rvbgyo".find(c));
    part1(&program)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        assert_eq!(part1(&parse("roygbv")), 11);
        assert_eq!(part1(&parse("vbgyor")), 30);
        assert_eq!(part1(&parse("vvvvvv")), 35);

        assert_eq!(part2(&parse("rybryb")), 32);
        assert_eq!(part2(&parse("vrvbvg")), 33);
        assert_eq!(part2(&parse("groovyyoyv")), 55);
        assert_eq!(part2(&parse("roygbvroygbvroygbv")), 103);

        Ok(())
    }
}
