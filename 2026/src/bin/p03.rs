use std::collections::HashSet;

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

type Trees = HashSet<(usize, usize)>;

fn main() -> Result<()> {
    let input = include_str!("../../input/p03.txt");

    let trees = parse(input);

    println!("Part 1: {}", part1(&trees));
    println!("Part 2: {}", part2(&trees));

    Ok(())
}

fn parse(input: &str) -> Trees {
    let mut trees = HashSet::new();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert((x, y));
            }
        }
    }

    trees
}

fn part1(trees: &Trees) -> u64 {
    let mut count = 0;

    for (x0, y0) in trees {
        for (x1, y1) in trees {
            // (x0, y0) is top left, filter (x1, y1) to bottom right
            if x1 <= x0 || y1 <= y0 { continue; }
            if x1 - x0 != y1 - y0 { continue; }

            if trees.contains(&(*x0, *y1)) && trees.contains(&(*x1, *y0)) {
                count += 1;
            }
        }
    }

    count
}

fn part2(trees: &Trees) -> u64 {
    let mut count = 0;

    for (x0, y0) in trees {
        for (x1, y1) in trees {
            // filter out all but top left edge for rotated or top edge for aligned
            if y1 < y0 || x1 >= x0 { continue; }

            let delta_x = x0 - x1;
            let delta_y = y1 - y0;

            if trees.contains(&(*x0 + delta_y, *y0 + delta_x)) && trees.contains(&(*x1 + delta_y, *y1 + delta_x)) {
                count += 1;
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() -> Result<()> {
        let input = "\
#.#.#
.....
#.#.#
.....
#.#.#";

        let t = parse(input);

        assert_eq!(part1(&t), 5);

        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let input = "\
#######
#######
#######
#######
#######
#######
#######";

        let t = parse(input);

        assert_eq!(part2(&t), 196);

        Ok(())
    }
}
