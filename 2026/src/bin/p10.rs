use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

const PATH: char = '.';
const CRYSTAL: char = '#';
const ROBOT: char = '@';
const SHELTER: char = 'S';

type V = (usize, usize);

#[derive(Debug)]
pub struct Region {
    grid: Vec<Vec<char>>,
    w: usize,
    h: usize,
    robots: Vec<V>,
    shelters: Vec<V>,
}

fn main() -> Result<()> {
    let input = include_str!("../../input/p10.txt");

    let regions = parse(input);

    println!("Part 1: {}", part1(&regions));
    println!("Part 2: {}", part2(&regions));

    Ok(())
}

pub fn parse(input: &str) -> Vec<Region> {
    let mut regions = vec![];

    for r in input.split("\n\n") {
        let grid: Vec<Vec<char>> = r.lines().map(|l| l.chars().collect()).collect();

        let w = grid[0].len();
        let h = grid.len();

        let mut robots = vec![];
        let mut shelters = vec![];
        for y in 0..h {
            for x in 0..w {
                if grid[y][x] == ROBOT {
                    robots.push((x, y));
                }
                if grid[y][x] == SHELTER {
                    shelters.push((x, y));
                }
            }
        }

        regions.push(Region { grid, w, h, robots, shelters } );
    }

    regions
}

pub fn part1(regions: &[Region]) -> u64 {
    let mut score = 1;

    for r in regions {
        score *= bfs(r);
    }

    score
}

pub fn part2(regions: &[Region]) -> u64 {
    let mut score = 1;

    for r in regions {
        score *= a_star(r);
    }

    score
}

fn bfs(region: &Region) -> u64 {
    // bfs each robot @ to S

    let mut score = 0;

    // for each robot
    for start in &region.robots {

        let mut queue = VecDeque::from([(0, *start)]); // cost, (x, y)
        let mut explored = HashSet::from([*start]); // (x, y)

        while let Some((cost, (x, y))) = queue.pop_front() {
            if region.shelters.contains(&(x, y)) {
                score += cost as u64;
                break;
            }

            for (nx, ny) in neighbours(region, x, y) {
                if region.grid[ny][nx] != CRYSTAL && explored.insert((nx, ny)) {
                    queue.push_back((cost + 1, (nx, ny)));
                }
            }
        }
    }

    score
}

// distance from every open cell to its shelter (multi-source bfs from all shelters;
// sections are disjoint so each cell only reaches its own shelter)
fn shelter_dist(region: &Region) -> Vec<Vec<u64>> {
    let mut dist = vec![vec![u64::MAX; region.w]; region.h];
    let mut queue = VecDeque::new();

    for &(x, y) in &region.shelters {
        dist[y][x] = 0;
        queue.push_back((x, y));
    }

    while let Some((x, y)) = queue.pop_front() {
        for (nx, ny) in neighbours(region, x, y) {
            if region.grid[ny][nx] != CRYSTAL && dist[ny][nx] == u64::MAX {
                dist[ny][nx] = dist[y][x] + 1;
                queue.push_back((nx, ny));
            }
        }
    }

    dist
}

fn a_star(region: &Region) -> u64 {
    let dist = shelter_dist(region);

    // each move shifts every robot by at most one, so the furthest robot's
    // distance is a lower bound on the moves left (admissible)
    let h = |robots: &[V]| robots.iter().map(|&(x, y)| dist[y][x]).max().unwrap_or(0);

    let start = region.robots.clone();
    let mut best: HashMap<Vec<V>, u64> = HashMap::from([(start.clone(), 0)]);
    let mut queue = BinaryHeap::from([Reverse((h(&start), 0, start))]); // (f, cost, robots)

    while let Some(Reverse((_, cost, robots))) = queue.pop() {
        // stale entry, a cheaper path to this state was already found
        if best[&robots] < cost {
            continue;
        }

        // all robots in shelters
        if h(&robots) == 0 {
            return cost;
        }

        for d in DIRS {
            let next = step_all(region, &robots, d);
            if next == robots {
                continue; // no robot could move
            }

            let next_cost = cost + 1;
            if best.get(&next).is_none_or(|&c| next_cost < c) {
                best.insert(next.clone(), next_cost);
                queue.push(Reverse((next_cost + h(&next), next_cost, next)));
            }
        }
    }

    panic!("no solution");
}

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn neighbours(region: &Region, x: usize, y: usize) -> Vec<V> {
    DIRS
        .iter()
        .filter_map(|(dx, dy)| {
            let nx = x.checked_add_signed(*dx)?;
            let ny = y.checked_add_signed(*dy)?;
            if nx < region.w && ny < region.h { Some((nx, ny)) } else { None }
        })
        .collect()
}

fn step_all(region: &Region, robots: &[V], (dx, dy): (isize, isize)) -> Vec<V> {
    robots
        .iter()
        .map(|&(x, y)| {
            // grid is walled, so no bounds issues in practice
            let nx = x.wrapping_add_signed(dx);
            let ny = y.wrapping_add_signed(dy);
            if region.grid[ny][nx] == CRYSTAL { (x, y) } else { (nx, ny) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        let input = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

        let regions = parse(input);
        //dbg!(&regions);
        assert_eq!(part1(&regions), 48384);
        assert_eq!(part2(&regions), 11424);

        Ok(())
    }
}
