//! Day 6: untangling a square grid of lights from its wiring.
//!
//! Both parts need the same thing: the grid position of every light. Instead
//! of walking the grid cell by cell, this solution gets every position from
//! two breadth-first searches and a bit of arithmetic:
//!
//! - Take a corner as the origin (0, 0), and a second corner on the same
//!   side, which sits at (n-1, 0). In a grid, the BFS distance is the
//!   Manhattan distance, so for a light at (x, y):
//!       d0 = x + y              (distance to the origin)
//!       d1 = (n-1 - x) + y      (distance to the other corner)
//! - Solving those two equations gives
//!       x = (d0 - d1 + n-1) / 2,   y = (d0 + d1 - (n-1)) / 2.
//!
//! The rebuilt grid is correct up to a rotation or a mirror image, which is
//! exactly the freedom part 2 removes: it tries the 8 symmetries of a square
//! and keeps the one that maps the anchor lights onto their given
//! coordinates. Rotations and flips keep Manhattan lengths, so the spacing
//! between lights is computed too instead of being assumed to be 1. If the
//! anchors don't pin down a single orientation (e.g. all in one line), the
//! code says so instead of picking one at random.
//!
//! IDs can have gaps, so they are mapped to dense indices 0..N once, and
//! everything after parsing works with plain `Vec`s. O(N) overall for N
//! lights.

use std::{
    collections::{HashMap, VecDeque},
    fmt, fs,
    ops::{Add, Mul, Sub},
};

const INPUT_FILE: &str = "inputs/day06.txt";
const ANCHORS: [(usize, Point); 3] = [
    (1, Point::new(47, 30)),
    (2, Point::new(29, 59)),
    (3, Point::new(56, 35)),
];
const TARGET: usize = 2026;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    const fn new(x: i64, y: i64) -> Self {
        Point { x, y }
    }

    fn manhattan(self) -> i64 {
        self.x.abs() + self.y.abs()
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<i64> for Point {
    type Output = Point;
    fn mul(self, k: i64) -> Point {
        Point::new(self.x * k, self.y * k)
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

/// One of the 8 symmetries of a square: optionally swap the axes, then
/// optionally negate each one.
#[derive(Debug, Clone, Copy)]
struct Orientation {
    swap: bool,
    flip_x: bool,
    flip_y: bool,
}

impl Orientation {
    fn all() -> impl Iterator<Item = Orientation> {
        (0..8).map(|bits| Orientation {
            swap: bits & 1 != 0,
            flip_x: bits & 2 != 0,
            flip_y: bits & 4 != 0,
        })
    }

    fn apply(self, p: Point) -> Point {
        let (x, y) = if self.swap { (p.y, p.x) } else { (p.x, p.y) };
        Point::new(
            if self.flip_x { -x } else { x },
            if self.flip_y { -y } else { y },
        )
    }
}

/// The wiring, with light IDs mapped to dense indices.
#[derive(Default)]
struct Lights {
    ids: Vec<usize>,              // index -> ID
    index: HashMap<usize, usize>, // ID -> index
    neighbors: Vec<Vec<usize>>,   // by index
}

impl Lights {
    fn parse(input: &str) -> Self {
        let mut lights = Lights::default();
        for line in input.lines().filter(|l| !l.trim().is_empty()) {
            let (id, others) = line.split_once('-').expect("missing '-'");
            let a = lights.intern(id.trim().parse().expect("bad light ID"));
            for other in others.split(',') {
                let b = lights.intern(other.trim().parse().expect("bad light ID"));
                lights.neighbors[a].push(b);
                lights.neighbors[b].push(a);
            }
        }
        // The same wire could be listed from both ends.
        for list in &mut lights.neighbors {
            list.sort_unstable();
            list.dedup();
        }
        lights
    }

    /// Index of `id`, giving it the next free one the first time it shows up.
    fn intern(&mut self, id: usize) -> usize {
        // The closure borrows `ids` and `neighbors` while `entry` borrows
        // `index`: closures capture individual fields, so that's allowed.
        *self.index.entry(id).or_insert_with(|| {
            self.ids.push(id);
            self.neighbors.push(Vec::new());
            self.ids.len() - 1
        })
    }

    /// BFS distance (in wires) from `start` to every light.
    fn distances(&self, start: usize) -> Vec<usize> {
        let mut dist = vec![usize::MAX; self.ids.len()];
        dist[start] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(i) = queue.pop_front() {
            for &j in &self.neighbors[i] {
                if dist[j] == usize::MAX {
                    dist[j] = dist[i] + 1;
                    queue.push_back(j);
                }
            }
        }
        dist
    }
}

/// The untangled grid: side length and the position of every light (by
/// index), up to rotation and mirroring.
struct Layout {
    side: usize,
    positions: Vec<Point>,
}

impl Layout {
    fn new(lights: &Lights) -> Self {
        let count = lights.ids.len();
        let side = count.isqrt();
        assert_eq!(side * side, count, "the lights don't form a square");

        let corners: Vec<usize> = (0..count)
            .filter(|&i| lights.neighbors[i].len() == 2)
            .collect();
        assert_eq!(corners.len(), 4, "a square grid has 4 corners");

        // Smallest ID as the origin, so every run builds the same layout.
        let origin = *corners.iter().min_by_key(|&&i| lights.ids[i]).unwrap();
        let from_origin = lights.distances(origin);
        // The two corners sharing a side with the origin are n-1 wires away
        // (the opposite one is 2(n-1)); either one works.
        let edge = side - 1;
        let along_side = *corners.iter().find(|&&c| from_origin[c] == edge).unwrap();
        let from_side = lights.distances(along_side);

        let n1 = edge as i64;
        let positions = from_origin
            .iter()
            .zip(&from_side)
            .map(|(&d0, &d1)| {
                let (d0, d1) = (d0 as i64, d1 as i64);
                Point::new((d0 - d1 + n1) / 2, (d0 + d1 - n1) / 2)
            })
            .collect();
        Layout { side, positions }
    }
}

fn part1(lights: &Lights, layout: &Layout) -> usize {
    let mid = (layout.side as i64 - 1) / 2;
    let center = Point::new(mid, mid);
    let i = layout.positions.iter().position(|&p| p == center).unwrap();
    lights.ids[i]
}

fn part2(lights: &Lights, layout: &Layout, anchors: &[(usize, Point)], target: usize) -> Point {
    let grid = |id: usize| layout.positions[lights.index[&id]];
    let (first_id, first_world) = anchors[0];
    let first_grid = grid(first_id);

    // Rotations and flips keep Manhattan lengths, so their ratio is the spacing.
    let (second_id, second_world) = anchors[1];
    let world_len = (second_world - first_world).manhattan();
    let grid_len = (grid(second_id) - first_grid).manhattan();
    assert!(
        grid_len > 0 && world_len % grid_len == 0,
        "inconsistent anchors"
    );
    let scale = world_len / grid_len;

    let place = |o: Orientation, id: usize| first_world + o.apply(grid(id) - first_grid) * scale;
    let fitting: Vec<Orientation> = Orientation::all()
        .filter(|&o| anchors.iter().all(|&(id, world)| place(o, id) == world))
        .collect();
    assert_eq!(fitting.len(), 1, "anchors must fix exactly one orientation");
    place(fitting[0], target)
}

fn main() {
    let input = fs::read_to_string(INPUT_FILE).expect("cannot read input");
    let lights = Lights::parse(&input);
    let layout = Layout::new(&lights);
    println!("{}", part1(&lights, &layout));
    println!("{}", part2(&lights, &layout, &ANCHORS, TARGET));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The puzzle's 3×3 example.
    const SMALL: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    /// A 5×5 grid with a gap in the IDs (no 13, a 50 in the middle), and
    /// lights 1, 2, 3 forming an L so they can fix the orientation:
    ///  1  2  7  4  5
    ///  6  3  8  9 10
    /// 11 12 50 14 15
    /// 16 17 18 19 20
    /// 21 22 23 24 25
    const GAPPED: &str = "\
1-2\n2-7\n7-4\n4-5\n6-1,3\n3-2,8\n8-7,9\n9-4,10\n10-5\n11-6,12\n12-3,50\n50-8,14\n\
14-9,15\n15-10\n16-11,17\n17-12,18\n18-50,19\n19-14,20\n20-15\n21-16,22\n22-17,23\n\
23-18,24\n24-19,25\n25-20\n";

    fn solve(input: &str) -> (Lights, Layout) {
        let lights = Lights::parse(input);
        let layout = Layout::new(&lights);
        (lights, layout)
    }

    #[test]
    fn part1_examples() {
        let (lights, layout) = solve(SMALL);
        assert_eq!(part1(&lights, &layout), 6);
        let (lights, layout) = solve(GAPPED);
        assert_eq!(part1(&lights, &layout), 50);
    }

    #[test]
    fn part2_examples() {
        let (lights, layout) = solve(SMALL);
        let anchors = [
            (1, Point::new(11, 20)),
            (2, Point::new(10, 22)),
            (3, Point::new(12, 20)),
        ];
        assert_eq!(part2(&lights, &layout, &anchors, 7), Point::new(12, 22));

        let (lights, layout) = solve(GAPPED);
        let anchors = [
            (1, Point::new(10, 15)),
            (2, Point::new(10, 16)),
            (3, Point::new(9, 16)),
        ];
        assert_eq!(part2(&lights, &layout, &anchors, 9), Point::new(9, 18));
    }

    #[test]
    fn part2_handles_spacing() {
        // The puzzle example, with lights 2 units apart instead of 1.
        let (lights, layout) = solve(SMALL);
        let anchors = [
            (1, Point::new(11, 20)),
            (2, Point::new(9, 24)),
            (3, Point::new(13, 20)),
        ];
        assert_eq!(part2(&lights, &layout, &anchors, 7), Point::new(13, 24));
    }

    #[test]
    #[should_panic(expected = "exactly one orientation")]
    fn part2_rejects_collinear_anchors() {
        // 4, 9, 2 are the top row of the example: a mirror image fits too.
        let (lights, layout) = solve(SMALL);
        let anchors = [
            (4, Point::new(0, 0)),
            (9, Point::new(1, 0)),
            (2, Point::new(2, 0)),
        ];
        part2(&lights, &layout, &anchors, 7);
    }

    #[test]
    fn eight_distinct_orientations() {
        let images: std::collections::HashSet<_> = Orientation::all()
            .map(|o| o.apply(Point::new(1, 2)))
            .map(|p| (p.x, p.y))
            .collect();
        assert_eq!(images.len(), 8);
    }
}
