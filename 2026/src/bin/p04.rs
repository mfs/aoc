type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

fn main() -> Result<()> {
    let input = include_str!("../../input/p04.txt");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));

    Ok(())
}

pub fn parse(s: &str) -> Vec<char> {
    s.chars().collect()
}

pub fn part1(s: &str) -> usize {
    s
        .lines()
        .map(|line| min_period(&parse(line)))
        .sum()
}

pub fn part2(s: &str) -> usize {
    let chars: Vec<char> = s.chars().filter(|&b| b != '\n').collect();

    min_period(&chars)
}

fn min_period(chs: &[char]) -> usize {
    (1..chs.len())
        .find(|&n| (0..n).all(|j| column_ok(chs.iter().skip(j).step_by(n).copied())))
        .unwrap_or(chs.len())
}

// A column is ok if all non-'?' bytes are the same. Exits at the first mismatch.
fn column_ok(mut col: impl Iterator<Item = char>) -> bool {
    let mut seen = None;

    col.all(|c| {
        if c == '?' {
            return true;
        }
        *seen.get_or_insert(c) == c
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        let input = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        assert_eq!(part1(input), 16);

        Ok(())
    }

    #[test]
    fn test2() -> Result<()> {
        let input = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        assert_eq!(part2(input), 16);

        Ok(())
    }


}
