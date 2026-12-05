use std::collections::{HashSet, VecDeque};

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

#[derive(Debug)]
pub enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}

impl Button {
    fn apply(&self, digits: u64) -> u64 {
        match self {
               Button::Append(n) => digits * 10 + n,
                Button::Multiply(n) => digits * n,
                Button::Divide(n) => digits / n,
                Button::Replace(a, b) => {
                    let mut d = to_digits(digits, 10);

                    for i in d.iter_mut() {
                        if *i == *a as u8 {
                            *i = *b as u8;
                        }
                    }

                    from_digits(&d)
                },
                Button::Oct => from_digits(&to_digits(digits, 8)),
                Button::Bksp => digits / 10,
        }
    }
}

fn main() -> Result<()> {
    let input = include_str!("../../input/p05.txt");

    let buttons = parse(input)?;

    println!("Part 1: {}", part1(&buttons));
    println!("Part 2: {}", part2(&buttons));

    Ok(())
}

pub fn parse(input: &str) -> Result<Vec<Button>> {
    let mut buttons = vec![];

    for button in input.split_whitespace() {
        let button = button.trim_matches(&['[', ']']);

        if button == "oct" {
            buttons.push(Button::Oct);
        } else if button == "bksp" {
            buttons.push(Button::Bksp);
        } else if let Some(s) = button.strip_prefix('*') {
            buttons.push(Button::Multiply(s.parse()?));
        } else if let Some(s) = button.strip_prefix('/') {
            buttons.push(Button::Divide(s.parse()?));
        } else if let Some(s) = button.split_once("->") {
            buttons.push(Button::Replace(s.0.parse()?, s.1.parse()?));
        } else {
            buttons.push(Button::Append(button.parse()?));
        }
    }

    Ok(buttons)
}

pub fn part1(buttons: &[Button]) -> u64 {
    reachable(buttons, 3, u64::MAX)
}

pub fn part2(buttons: &[Button]) -> u64 {
    reachable(buttons, u32::MAX, 10000)
}

// Sum of every value below `limit` reachable from 0 in at most `max_depth`
// presses. BFS visits each value first at its minimal depth, so
// deduplicating on value alone is safe.
fn reachable(buttons: &[Button], max_depth: u32, limit: u64) -> u64 {
    let mut seen = HashSet::from([0]); // (digits)
    let mut queue = VecDeque::from([(0, 0)]); // (digits, depth)

    while let Some((digits, depth)) = queue.pop_front() {
        if depth == max_depth {
            continue;
        }
        for b in buttons {
            let d = b.apply(digits);
            if d < limit && seen.insert(d) {
                queue.push_back((d, depth + 1));
            }
        }
    }

    seen.iter().sum()
}

fn to_digits(mut n: u64, base: u64) -> Vec<u8> {
    if n == 0 {
        return vec![0];
    }
    let mut digits = Vec::with_capacity(10);
    while n > 0 {
        digits.push((n % base) as u8);
        n /= base;
    }
    digits.reverse(); // most significant first
    digits
}

fn from_digits(digits: &[u8]) -> u64 {
    digits.iter().fold(0, |acc, &d| acc * 10 + d as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let buttons = parse(input)?;

        assert_eq!(part1(&buttons), 4268);
        assert_eq!(part2(&buttons), 35332647);
        Ok(())
    }
}


