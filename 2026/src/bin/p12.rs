use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

#[derive(Debug)]
pub struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

type Rooms = HashMap<char, Room>;

fn main() -> Result<()> {
    let input = include_str!("../../input/p12.txt");

    if !input.trim().is_empty() {
        let rooms = parse(input);
        println!("Part 1: {}", part1(&rooms, 8));
    }

    Ok(())
}

pub fn parse(input: &str) -> Rooms {
    let mut rooms = Rooms::new();

    for r in input.split("\n\n\n") {
        let mut room_name: char = ' ';
        let mut room_mundane: Vec<Vec<char>> = vec![];
        let mut room_recursive: Vec<Vec<char>> = vec![];

        for chunk in r.split("\n\n") {
            if let Some(s) = chunk.strip_prefix("Room \"") {
               room_name = s.chars().nth(0).unwrap();
            } else if chunk.contains('#') {
                // mundane
                room_mundane = chunk.split_whitespace().map(|s| s.chars().collect()).collect();
            } else {
                // recursive
                room_recursive = chunk.split_whitespace().map(|s| s.chars().collect()).collect();
            }
        }

        rooms.insert(room_name, Room { recursive: room_recursive, mundane: room_mundane });
    }

    rooms
}

// Sides are indexed N = 0, E = 1, S = 2, W = 3 everywhere. Opposite side is (s + 2) % 4.
const E: usize = 1;
const W: usize = 3;

const DIRS: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

// shortest path between the midpoint openings of a block's sides: `dist[from][to]`.
type Dist = [[Option<u64>; 4]; 4];

// (x, y) of the opening on `side` of an `n` x `n` grid: always the midpoint.
fn door(side: usize, n: usize) -> (usize, usize) {
    let m = n / 2;
    [(m, 0), (n - 1, m), (m, n - 1), (0, m)][side]
}

pub fn part1(rooms: &Rooms, expansions: usize) -> u64 {
    let mut level: HashMap<char, Dist> = rooms
        .iter()
        .map(|(&name, room)| (name, mundane(&room.mundane)))
        .collect();

    for _ in 0..=expansions {
        level = rooms
            .iter()
            .map(|(&name, room)| (name, recursive(&room.recursive, &level)))
            .collect();
    }

    level[&'T'][W][E].expect("no path from left to right")
}

// depth 0: BFS the mundane grid from each side's opening.
// this is straight forward.
fn mundane(grid: &[Vec<char>]) -> Dist {
    let n = grid.len();
    let mut dist = Dist::default();

    for (from, out) in dist.iter_mut().enumerate() {
        let (x, y) = door(from, n);
        let mut seen = vec![vec![None; n]; n];
        seen[y][x] = Some(0);
        let mut queue = VecDeque::from([(x, y)]);

        while let Some((x, y)) = queue.pop_front() {
            let d = seen[y][x].unwrap();
            for (dx, dy) in DIRS {
                let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                if nx < n && ny < n && grid[ny][nx] == '.' && seen[ny][nx].is_none() {
                    seen[ny][nx] = Some(d + 1);
                    queue.push_back((nx, ny));
                }
            }
        }

        for to in (0..4).filter(|&to| to != from) {
            let (x, y) = door(to, n);
            out[to] = seen[y][x];
        }
    }

    dist
}

// depth d > 0: Dijkstra over the children's side openings (4 per child). I'm assuming
// only the mid openings on each side and this seems to work? Not sure if this is just luck
// but all tests pass and I get the correct answer. Not sure.
fn recursive(template: &[Vec<char>], below: &HashMap<char, Dist>) -> Dist {
    let n = template.len();
    let node = |x: usize, y: usize, side: usize| (y * n + x) * 4 + side;

    let mut adj = vec![vec![]; n * n * 4];
    for (y, line) in template.iter().enumerate() {
        for (x, room) in line.iter().enumerate() {
            let child = &below[room];
            for from in 0..4 {
                for (to, w) in child[from].iter().enumerate() {
                    if let Some(w) = *w {
                        adj[node(x, y, from)].push((node(x, y, to), w));
                    }
                }
                let (dx, dy) = DIRS[from];
                let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                if nx < n && ny < n {
                    adj[node(x, y, from)].push((node(nx, ny, (from + 2) % 4), 1));
                }
            }
        }
    }

    let mut dist = Dist::default();
    for (from, out) in dist.iter_mut().enumerate() {
        let (x, y) = door(from, n);

        let start = node(x, y, from);
        let mut best = vec![u64::MAX; adj.len()];
        best[start] = 0;

        let mut heap = BinaryHeap::from([Reverse((0, start))]);

        while let Some(Reverse((d, u))) = heap.pop() {
            if d > best[u] {
                continue;
            }
            for &(v, w) in &adj[u] {
                if d + w < best[v] {
                    best[v] = d + w;
                    heap.push(Reverse((d + w, v)));
                }
            }
        }

        for to in (0..4).filter(|&to| to != from) {
            let (x, y) = door(to, n);
            let d = best[node(x, y, to)];
            out[to] = (d != u64::MAX).then_some(d);
        }
    }

    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        let input = r##"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"##;

        let rooms = parse(input);
        assert_eq!(40, part1(&rooms, 0));
        assert_eq!(19472200, part1(&rooms, 8));
        Ok(())
    }
}
