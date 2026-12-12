use std::collections::HashMap;

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

#[derive(Debug)]
pub enum Ins {
    Add(i64),
    AddLess(i64, i64),
    AddGreater(i64, i64),
    Sub(i64),
    SubLess(i64, i64),
    SubGreater(i64, i64),
}

fn main() -> Result<()> {
    let input = include_str!("../../input/p11.txt");

    let instructions = parse(input)?;

    println!("Part 1: {}", part1(2026, &instructions));

    println!("Part 2: {}", part2(&instructions));

    Ok(())
}

pub fn parse(input: &str) -> Result<Vec<Ins>> {
    let mut ins = vec![];

    for line in input.lines() {
        let tokens: Vec<_> = line.split_whitespace().collect();
        let len = tokens.len();

        if len == 5 && tokens[3] == "+" {
            ins.push(Ins::Add(tokens[4].parse()?));
        } else if len == 5 && tokens[3] == "-" {
            ins.push(Ins::Sub(tokens[2].parse()?));
        } else if tokens[3] == "+" && tokens[7] == "<" {
            ins.push(Ins::AddLess(tokens[4].parse()?, tokens[8].parse()?));
        } else if tokens[3] == "+" && tokens[7] == ">" {
            ins.push(Ins::AddGreater(tokens[4].parse()?, tokens[8].parse()?));
        } else if tokens[3] == "-" && tokens[7] == "<" {
            ins.push(Ins::SubLess(tokens[2].parse()?, tokens[8].parse()?));
        } else if tokens[3] == "-" && tokens[7] == ">" {
            ins.push(Ins::SubGreater(tokens[2].parse()?, tokens[8].parse()?));
        }
    }

    Ok(ins)
}

pub fn part1(acc: i64, instructions: &[Ins]) -> i64 {
    let mut acc = acc;

    for ins in instructions {
        use Ins::*;
        match ins {
            Add(x) => acc += x,
            Sub(x) => acc = x - acc,
            AddLess(x, l) => {
                if acc < *l { acc += x; }
            },
            AddGreater(x, l) => {
                if acc > *l { acc += x; }
            },
            SubLess(x, l) => {
                if acc < *l { acc = x - acc; }
            },
            SubGreater(x, l) => {
                if acc > *l { acc = x - acc; }
            }
        }
    }

    acc
}

type Range = (i128, i128);

// Applies the instruction's transform to a whole range, ignoring its
// condition. `x + a` shifts the range; `a - x` also flips its ends so that
// `lo <= hi` still holds.
fn apply(ins: &Ins, (lo, hi): Range) -> Range {
    use Ins::*;
    match *ins {
        Add(x) | AddLess(x, _) | AddGreater(x, _) => {
            let x = x as i128;
            (lo + x, hi + x)
        }
        Sub(x) | SubLess(x, _) | SubGreater(x, _) => {
            let x = x as i128;
            (x - hi, x - lo)
        }
    }
}

// Cuts a range into the part where the instruction's condition holds
// (taken) and the part where it doesn't (not taken). Either part may be
// empty. Unconditional instructions take the whole range.
fn split(ins: &Ins, (lo, hi): Range) -> (Option<Range>, Option<Range>) {
    // Returns None for an empty range.
    let range = |lo: i128, hi: i128| (lo <= hi).then_some((lo, hi));

    use Ins::*;
     match *ins {
        Add(_) | Sub(_) => (Some((lo, hi)), None),
        AddLess(_, l) | SubLess(_, l) => {
            let l = l as i128;
            (range(lo, hi.min(l - 1)), range(lo.max(l), hi))
        }
        AddGreater(_, l) | SubGreater(_, l) => {
            let l = l as i128;
            (range(lo.max(l + 1), hi), range(lo, hi.min(l)))
        }
    }
}

// Every instruction applies either `x + a` or `a - x`. Both are one-to-one
// and map a range onto a range, and a condition cuts a range into at most
// two pieces. So we push ranges of inputs forward instead of single values:
// inside each range every value comes from exactly one input.
pub fn part2(instructions: &[Ins]) -> i64 {
    let bound = 10i128.pow(20);
    let mut ranges: HashMap<Range, i64> = HashMap::from([((-bound, bound), 1)]);

    for ins in instructions {
        let mut next = HashMap::new();
        for (range, count) in ranges {
            let (taken, not_taken) = split(ins, range);
            if let Some(taken) = taken {
                *next.entry(apply(ins, taken)).or_default() += count;
            }
            if let Some(not_taken) = not_taken {
                *next.entry(not_taken).or_default() += count;
            }
        }
        ranges = next;
    }

    ranges
        .into_iter()
        .filter(|&((lo, hi), _)| lo <= 2026 && 2026 <= hi)
        .map(|(_, count)| count)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        let input = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

        let instructions = parse(input)?;

        assert_eq!(part1(2026, &instructions), 3545);

        assert_eq!(part2(&instructions), 40);

        Ok(())
    }
}
