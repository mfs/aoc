use std::collections::HashMap;

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

pub type Ids = Vec<u64>;

fn main() -> Result<()> {
    let input = include_str!("../../input/p01.txt");

    let ids = parse(input)?;

    let (part1, part2) = solve(&ids);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

pub fn parse(input: &str) -> Result<Ids> {
    Ok(input.lines().map(str::parse).collect::<Result<_, _>>()?)
}

pub fn solve(ids: &[u64]) -> (u64, u64) {
    let mut counts: HashMap<u64, u64> = HashMap::new();

    for &n in ids {
        *counts.entry(n).or_default() += 1;
    }

    let mut id_count: Vec<(u64, u64)> = counts.into_iter().collect();

    id_count.sort_unstable_by_key(|&(_, count)| count);

    let part1 = id_count.iter().rev().take(3).map(|&(id, _)| id).product();
    let part2 = id_count.iter().take(3).map(|&(id, _)| id).product();

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        let input = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

        assert_eq!(solve(&parse(input)?) , (186276, 193050));

        Ok(())
    }
}
