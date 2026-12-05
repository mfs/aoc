use std::collections::HashSet;

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

pub type Trees = HashSet<(usize, usize)>;

fn main() -> Result<()> {
    let input = include_str!("../../input/p03.txt");

    let (trees, w, h) = parse(input);

    println!("Part 1: {}", part1(&trees, w, h));
    println!("Part 2: {}", part2(&trees));

    Ok(())
}

pub fn parse(input: &str) -> (Trees, usize, usize) {
    let mut trees = HashSet::new();

    let mut width = 0;
    let mut height = 0;

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert((x, y));
            }
        }
        width = width.max(line.len());
        height = y + 1;
    }

    (trees, width, height)
}

pub fn part1(trees: &Trees, w: usize, h: usize) -> u64 {
    let mut count = 0;

    for (x0, y0) in trees {
        let sq = std::cmp::min(w - x0, h - y0);
        for d in 1..sq {
            if trees.contains(&(*x0 + d, *y0)) && trees.contains(&(*x0, *y0 + d)) && trees.contains(&(*x0 + d, *y0 + d)) {
                count += 1;
            }
        }
    }

    count
}

pub fn part2(trees: &Trees) -> u64 {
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

        let (t, w, h) = parse(input);

        assert_eq!(part1(&t, w, h), 5);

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

        let (t, _, _) = parse(input);

        assert_eq!(part2(&t), 196);

        Ok(())
    }
}
