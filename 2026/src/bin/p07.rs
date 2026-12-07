use std::collections::{HashMap, HashSet};

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

type Instructions = Vec<(String, Instruction)>;

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Instruction {
    At(i32, i32),
    From(i32, i32, String),
    Between(String, String),
}

fn main() -> Result<()> {
    let input = include_str!("../../input/p07.txt");
    let instructions = parse(input)?;

    println!("Part 1: {}", part1(&instructions));
    println!("Part 2: {}", part2(&instructions));

    Ok(())
}

pub fn parse(input: &str) -> Result<Instructions> {
    let mut instructions = Instructions::new();

    for line in input.lines() {
        let tokens: Vec<_> = line.split(&[' ', ',']).collect();
        if tokens[2] == "at" {
            instructions.push((tokens[0].into(), Instruction::At(tokens[3].parse()?, tokens[4].parse()?)));
        } else if tokens[4] == "from" {
            instructions.push((tokens[0].into(), Instruction::From(tokens[2].parse()?, tokens[3].parse()?, tokens[5].into())));
        } else {
            instructions.push((tokens[0].into(), Instruction::Between(tokens[3].into(), tokens[5].into())));
        }
    }

    // so we can binary search
    instructions.sort_unstable();

    Ok(instructions)
}

pub fn part1(instructions: &Instructions) -> String {
    let (x, y) = eval("SHOVEL", instructions, &mut HashSet::new()).unwrap();

    format!("{},{}", x, y)
}

// All instructions defining `val` (empty slice if none).
fn rules<'a>(val: &str, instructions: &'a Instructions) -> &'a [(String, Instruction)] {
    let start = instructions.partition_point(|(n, _)| n.as_str() < val);
    let end = instructions.partition_point(|(n, _)| n.as_str() <= val);

    &instructions[start..end]
}

fn eval<'a>(val: &'a str, instructions: &'a Instructions, visiting: &mut HashSet<&'a str>) -> Option<(i32, i32)> {
    // already on the current path: cycle, give up on this branch
    if !visiting.insert(val) {
        return None;
    }

    let mut result = None;
    for (_, ins) in rules(val, instructions) {
        result = match ins {
            Instruction::At(x, y) => Some((*x, *y)),
            Instruction::From(x, y, loc) => {
                eval(loc, instructions, visiting).map(|(lx, ly)| (lx + x, ly + y))
            },
            Instruction::Between(a, b) => eval(a, instructions, visiting)
                .zip(eval(b, instructions, visiting))
                .map(|((ax, ay), (bx, by))| ((ax + bx) / 2, (ay + by) / 2)),
        };
        if result.is_some() {
            break;
        }
    }

    visiting.remove(val);
    result
}

pub fn part2(instructions: &Instructions) -> String {
    // Treat every instruction as a linear equation and solve them all at
    // once. x and y never mix, so they share one coefficient matrix and only
    // the right-hand side differs. Solve both together with two rhs columns.

    // collect all names and allocate indices in row
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut names: Vec<&str> = vec![];

    let mut register_name = |n| {
        index.entry(n).or_insert_with(|| { names.push(n); names.len() - 1 });
    };

    for (name, ins) in instructions {
        register_name(name.as_str());
        match ins {
            Instruction::At(_, _) => {},
            Instruction::From(_, _, loc) => register_name(loc.as_str()),
            Instruction::Between(a, b) => {
                register_name(a.as_str());
                register_name(b.as_str());
            },
        }
    }

    // Columns 0..n are names, column n is rhs_x,
    // column n + 1 is rhs_y. So each row has width n + 2.
    let n = names.len();

    // Build matrix. Width is n (names) + 2 (x & y rhs). Height is number of instructions.
    // For row r, instruction (name, ins), with N = index[name]:
    //   At(x, y)          | e.g. Nx = x            | m[r][N] += 1;                             rhs = (x, y)
    //   From(dx, dy, loc) | e.g. Nx - Lx = dx      | m[r][N] += 1; m[r][L] -= 1;               rhs = (dx, dy)
    //   Between(a, b)     | e.g. 2Nx - Ax - Bx = 0 | m[r][N] += 2; m[r][A] -= 1; m[r][B] -= 1; rhs = (0, 0)
    let mut m: Vec<Vec<i64>> = vec![vec![0; n + 2]; instructions.len()];

    for (r, (name, ins)) in instructions.iter().enumerate() {
        match ins {
            Instruction::At(x, y) => {
                m[r][index[&**name]] += 1;
                m[r][n] = *x as i64;
                m[r][n + 1] = *y as i64;
            },
            Instruction::From(dx, dy, loc) => {
                m[r][index[&**name]] += 1;
                m[r][index[&**loc]] -= 1;
                m[r][n] = *dx as i64;
                m[r][n + 1] = *dy as i64;
            },
            Instruction::Between(a, b) => {
                m[r][index[&**name]] += 2;
                m[r][index[&**a]] -= 1;
                m[r][index[&**b]] -= 1;
                m[r][n] = 0;
                m[r][n + 1] = 0;
            },
        }
    }

    // Gauss-Jordan elimination (integer, fraction-free)
    let rows = m.len();
    let mut pivot_row = 0;
    let mut pivot_of_col: Vec<Option<usize>> = vec![None; n];

    for col in 0..n {
        if pivot_row == rows {
            break;
        }

        // find a row at or below pivot_row with a non-zero in this column
        let Some(found) = (pivot_row..rows).find(|&r| m[r][col] != 0) else {
            continue; // free column
        };
        m.swap(pivot_row, found);

        // copy so we can mutate other rows of m while reading the pivot
        let pivot = m[pivot_row].clone();
        let p = pivot[col];

        for r in 0..rows {
            if r == pivot_row || m[r][col] == 0 {
                continue;
            }

            // row_r = (p/g) * row_r - (f/g) * pivot, with g = gcd(p, f).
            // Dividing by g first keeps the multipliers as small as possible.
            let f = m[r][col];
            let g = gcd(p, f);
            let (pm, fm) = (p / g, f / g);

            let row = &mut m[r];
            for (v, &pv) in row.iter_mut().zip(&pivot) {
                *v = *v * pm - pv * fm;
            }
            reduce(row);
        }

        pivot_of_col[col] = Some(pivot_row);
        pivot_row += 1;
    }

    // rows below the last pivot are all zero in the name columns, so their
    // rhs must be zero too, otherwise the equations contradict each other
    for row in &m[pivot_row..] {
        assert!(row[n] == 0 && row[n + 1] == 0, "inconsistent equations");
    }

    let cx = index["X"];

    if let Some(r) = pivot_of_col[index["X"]] {
        let c = m[r][cx];
        let x = m[r][n] / c;
        let y = m[r][n+1] / c;

        return format!("{},{}", x, y);
    }

    "not found".into()
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// Divide a row by the gcd of all its entries to keep the numbers small.
fn reduce(row: &mut [i64]) {
    let g = row.iter().fold(0, |g, &v| gcd(g, v));
    if g > 1 {
        row.iter_mut().for_each(|v| *v /= g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        let input = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        let locations = parse(input)?;
        dbg!(&locations);

        assert_eq!(part1(&locations), "10185,13797");
        Ok(())
    }
}
