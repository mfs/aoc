use std::collections::{HashMap, HashSet};

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

type Edges = HashMap<u32, Vec<u32>>;
type Grid = Vec<Vec<u32>>;

fn main() -> Result<()> {
    let input = include_str!("../../input/p06.txt");

    let edges = parse(input)?;
    let grid = make_grid(&edges);

    let (part1, part2) = solve(&grid);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

pub fn parse(input: &str) -> Result<Edges> {
    let mut edges = Edges::new();

    for line in input.lines() {
        let tokens: Vec<u32> = line.split(&['-',',']).map(|s| s.parse()).collect::<Result<_, _>>()?;

        for &x in &tokens[1..] {
            edges.entry(tokens[0]).or_default().push(x);
            edges.entry(x).or_default().push(tokens[0]);
        }
    }

    Ok(edges)
}

pub fn make_grid(edges: &Edges) -> Grid {
    let corners: Vec<u32> = edges.iter().filter(|(_, x)| x.len() == 2).map(|x| x.0).copied().collect();
    let width = edges.keys().count().isqrt();

    let mut placed = HashSet::new();
    let mut grid = vec![vec![0; width]; width];

    grid[0][0] = corners[0];
    placed.insert(corners[0]);

    for y in 0..width {
        for x in 0..width {
            if (x, y) == (0, 0) { continue; } // first id is prefilled above

            if y == 0 {
                // first row, get all neighbours on edge.
                // x = 1 returns two ids, one for each side, we just take the first.
                // remainder of row only returns one id.
                let n = edges[&grid[y][x - 1]]
                    .iter()
                    .filter(|x| !placed.contains(x))
                    .filter(|x| edges[x].len() < 4)
                    .nth(0)
                    .unwrap();

                grid[y][x] = *n;
                placed.insert(*n);

            } else {
                // remaining rows. We know above row entries have one remaining edge
                let up = edges[&grid[y - 1][x]]
                    .iter()
                    .filter(|x| !placed.contains(x))
                    .nth(0)
                    .unwrap();

                grid[y][x] = *up;
                placed.insert(*up);
            }
        }
    }

    grid
}

pub fn solve(grid: &Grid) -> (u32, String) {
    // part 1
    let d = grid.len();

    // part 2
    let mut cur = grid.clone();

    // ID_1 (47, 30)   ID_2 (29, 59)   ID_3 (56, 35)
    let mut id_1 = (0, 0);
    let mut id_2 = (0, 0);
    let mut id_3 = (0, 0);
    let mut id_2026 = (0, 0);

    for i in 0..8 {
        for y in 0..41 {
            for x in 0..41 {
                match cur[y][x] {
                    1 => id_1 = (x, y),
                    2 => id_2 = (x, y),
                    3 => id_3 = (x, y),
                    2026 => id_2026 = (x, y),
                    _ => {},
                }
            }
        }

        // check for correct orrientation based on ordering of given points
        if id_2.0 < id_1.0 && id_1.0 < id_3.0 && id_1.1 < id_3.1 && id_3.1 < id_2.1 {
            break;
        }

        cur = rotate(&cur);
        if i == 3 {
            cur = flip(&cur);
        }
    }

    (grid[d/2][d/2], format!("{},{}", id_2026.0 + 47 - id_1.0, id_2026.1 + 30 - id_1.1))
}

fn rotate(g: &Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    let h = g.len();
    let w = g[0].len();
    (0..w).map(|r| (0..h).map(|c| g[h - 1 - c][r]).collect()).collect()
}

fn flip(grid: &Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    grid.iter().map(|row| row.iter().rev().cloned().collect()).collect()
}

