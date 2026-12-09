type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

const OBS: char = '#';
const DAMAGED: char = '.';
const VERT: char = '|';
const HORIZ: char = '-';
const NW: char = 'F';
const NE: char = '7';
const SW: char = 'L';
const SE: char = 'J';

#[derive(Clone, Debug)]
pub struct Grid {
    grid: Vec<Vec<char>>,
    w: usize,
    h: usize,
}

impl Grid {
    fn at(&self, x: i32, y: i32) -> char {
        if x >= 0 && x < self.w as i32 && y >= 0 && y < self.h as i32 {
            return self.grid[y as usize][x as usize];
        }

        '#'
    }
}

fn main() -> Result<()> {
    let input = include_str!("../../input/p09.txt");

    let grid = parse(input);
    println!("Part 1: {}", part1(&grid));
    println!("Part 2: {}", part2(&grid));

    Ok(())
}

pub fn parse(input: &str) -> Grid {
    let grid: Vec<Vec<char>> = input.lines().map(|s| s.chars().collect()).collect();

    let w = grid[0].len();
    let h = grid.len();

    Grid { grid, w, h }
}

pub fn part1(grid: &Grid) -> u64 {
    solve(grid, false)
}

pub fn part2(grid: &Grid) -> u64 {
    solve(grid, true)
}

fn solve(grid: &Grid, avoid_small_loops: bool) -> u64 {
    let mut grid = grid.clone();

    // The finished pipe is one loop through every cell that isn't '#'.
    let traces = grid.grid.iter().flatten().filter(|&&c| c != OBS).count();

    // need to loop
    loop {
        let mut done = true;

        for y in 0..grid.h as i32 {
            for x in 0..grid.w as i32 {
                if grid.at(x, y) != DAMAGED { continue; }

                let mut conns = is_open(&grid, x, y);

                if avoid_small_loops {
                    conns = prune_small_loops(&grid, x, y, conns, traces);
                }

                // Each shape matches if either:
                //   - its two directions are Must and the others aren't, or
                //   - its two directions are the only ones that aren't No.
                use Conn::*;
                #[rustfmt::skip]
                let c = match conns {
                    //  N          S              E              W
                    // corners
                    (Maybe | No,   Must,          Must,          Maybe | No)   => NW,
                    (No,           Must | Maybe,  Must | Maybe,  No)           => NW,
                    (Maybe | No,   Must,          Maybe | No,    Must)         => NE,
                    (No,           Must | Maybe,  No,            Must | Maybe) => NE,
                    (Must,         Maybe | No,    Must,          Maybe | No)   => SW,
                    (Must | Maybe, No,            Must | Maybe,  No)           => SW,
                    (Must,         Maybe | No,    Maybe | No,    Must)         => SE,
                    (Must | Maybe, No,            No,            Must | Maybe) => SE,

                    // lines
                    (Must,         Must,          Maybe | No,    Maybe | No)   => VERT,
                    (Must | Maybe, Must | Maybe,  No,            No)           => VERT,
                    (Maybe | No,   Maybe | No,    Must,          Must)         => HORIZ,
                    (No,           No,            Must | Maybe,  Must | Maybe) => HORIZ,

                    // ambiguous or no fit
                    _ => continue,
                };

                grid.grid[y as usize][x as usize] = c;
                done = false;
            }
        }

        if done { break; }
    }

    let mut score = 0;

    for y in 0..grid.h {
        for x in 0..grid.w {
            let us = match grid.at(x as i32, y as i32) {
                VERT => 2,
                HORIZ => 3,
                NW => 5,
                NE => 7,
                SW => 11,
                SE => 13,
                _ => 0,
            };

            score += us * (1 + x * 1000 + y);
        }
    }

    score as u64
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Conn { Must, Maybe, No }

// (N, S, E, W)
fn is_open(grid: &Grid, x: i32, y: i32) -> (Conn, Conn, Conn, Conn) {
    let f = |c: char, toward: &[char]| {
        if c == DAMAGED {
            Conn::Maybe
        } else if toward.contains(&c) {
            Conn::Must
        } else {
            Conn::No
        }
    };

    (
        f(grid.at(x, y - 1), &[NW, NE, VERT]),
        f(grid.at(x, y + 1), &[SW, SE, VERT]),
        f(grid.at(x + 1, y), &[NE, SE, HORIZ]),
        f(grid.at(x - 1, y), &[NW, SW, HORIZ]),
    )
}

const UP: (i32, i32) = (0, -1);
const DOWN: (i32, i32) = (0, 1);
const RIGHT: (i32, i32) = (1, 0);
const LEFT: (i32, i32) = (-1, 0);
// Same order as is_open: (N, S, E, W)
const DIRS: [(i32, i32); 4] = [UP, DOWN, RIGHT, LEFT];

fn exits(c: char) -> Option<[(i32, i32); 2]> {
    match c {
        VERT => Some([UP, DOWN]),
        HORIZ => Some([RIGHT, LEFT]),
        NW => Some([DOWN, RIGHT]),
        NE => Some([DOWN, LEFT]),
        SW => Some([UP, RIGHT]),
        SE => Some([UP, LEFT]),
        _ => None,
    }
}

// Part 2 rule: if the pipe leaving through a Must side comes back to another
// side of this cell, joining those two sides would close a loop. Unless that
// loop covers every trace, it's wrong, so that other side becomes No.
fn prune_small_loops(
    grid: &Grid,
    x: i32,
    y: i32,
    (n, s, e, w): (Conn, Conn, Conn, Conn),
    traces: usize,
) -> (Conn, Conn, Conn, Conn) {
    let mut conns = [n, s, e, w];
    for from in 0..4 {
        if conns[from] != Conn::Must { continue; }
        for to in 0..4 {
            if to != from && closes_small_loop(grid, x, y, DIRS[from], DIRS[to], traces) {
                conns[to] = Conn::No;
            }
        }
    }
    (conns[0], conns[1], conns[2], conns[3])
}

// Follow the pipe from the neighbour at `from` until it hits a gap or
// reaches the neighbour at `to`.
fn closes_small_loop(
    grid: &Grid,
    x: i32,
    y: i32,
    from: (i32, i32),
    to: (i32, i32),
    traces: usize,
) -> bool {
    let target = (x + to.0, y + to.1);
    let (mut px, mut py) = (x + from.0, y + from.1);
    let mut heading = from;
    let mut len = 2; // this cell + the target

    while (px, py) != target {
        let Some(ex) = exits(grid.at(px, py)) else { return false };
        let back = (-heading.0, -heading.1);
        heading = if ex[0] == back { ex[1] } else if ex[1] == back { ex[0] } else { return false };
        len += 1;
        px += heading.0;
        py += heading.1;
    }

    len < traces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        let input = "\
...#..
......
F...F.
L..7..
......
...#..";

        let grid = parse(input);

        assert_eq!(part1(&grid), 290521);
        assert_eq!(part2(&grid), 662985);

        Ok(())
    }
}
