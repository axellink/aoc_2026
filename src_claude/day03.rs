//! Day 3: counting squares of trees.
//!
//! The map goes into a flat `Vec<bool>` for O(1) "is there a tree at (x, y)?"
//! lookups. Coordinates are signed, and anything off the map is simply "no
//! tree", so the geometry never needs its own bounds checks.
//!
//! Part 1 (axis-aligned): trees are kept sorted by (x, y), i.e. column by
//! column, top to bottom. Each pair of trees in a column is the left edge of
//! a candidate square, and the two right corners are checked in the grid.
//! O(Σ k²) for k trees per column.
//!
//! Part 2 (any rotation): each pair of trees is a candidate edge (dx, dy);
//! the other two corners are the pair shifted by that edge rotated 90°.
//! A square's four edges are one vector rotated four times, so exactly one of
//! them has dx > 0 && dy >= 0: counting only that edge counts each square
//! once. With trees sorted by x, the candidates with dx > 0 form a suffix of
//! the list. O(P²) for P trees, which is optimal for this approach, since
//! P points can form about P²/12 squares.

use std::fs;

const INPUT_FILE: &str = "inputs/day03.txt";

struct Map {
    width: i32,
    height: i32,
    trees: Vec<bool>,
    /// Tree positions sorted by (x, y): column by column, top to bottom.
    points: Vec<(i32, i32)>,
}

impl Map {
    fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(|l| l.trim_end().as_bytes()).collect();
        let height = rows.len();
        let width = rows.iter().map(|r| r.len()).max().unwrap_or(0);

        let mut trees = vec![false; width * height];
        for (y, row) in rows.iter().enumerate() {
            for (x, &c) in row.iter().enumerate() {
                trees[y * width + x] = c == b'#';
            }
        }

        let points = (0..width)
            .flat_map(|x| (0..height).map(move |y| (x, y)))
            .filter(|&(x, y)| trees[y * width + x])
            .map(|(x, y)| (x as i32, y as i32))
            .collect();

        Map {
            width: width as i32,
            height: height as i32,
            trees,
            points,
        }
    }

    fn has_tree(&self, (x, y): (i32, i32)) -> bool {
        (0..self.width).contains(&x)
            && (0..self.height).contains(&y)
            && self.trees[(y * self.width + x) as usize]
    }
}

fn part1(map: &Map) -> usize {
    let mut count = 0;
    for column in map.points.chunk_by(|a, b| a.0 == b.0) {
        for (i, &(x, y1)) in column.iter().enumerate() {
            for &(_, y2) in &column[i + 1..] {
                let side = y2 - y1;
                if map.has_tree((x + side, y1)) && map.has_tree((x + side, y2)) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part2(map: &Map) -> usize {
    let points = &map.points;
    let mut count = 0;
    for &(x1, y1) in points {
        // Sorted by x: every point with dx > 0 comes after this point's column.
        let start = points.partition_point(|&(x, _)| x <= x1);
        for &(x2, y2) in &points[start..] {
            let (dx, dy) = (x2 - x1, y2 - y1);
            if dy >= 0 && map.has_tree((x1 - dy, y1 + dx)) && map.has_tree((x2 - dy, y2 + dx)) {
                count += 1;
            }
        }
    }
    count
}

fn main() {
    let input = fs::read_to_string(INPUT_FILE).expect("cannot read input");
    let map = Map::parse(&input);
    println!("{}", part1(&map));
    println!("{}", part2(&map));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p1(input: &str) -> usize {
        part1(&Map::parse(input))
    }

    fn p2(input: &str) -> usize {
        part2(&Map::parse(input))
    }

    const CORNERS: &str = "#...#\n.....\n.....\n.....\n#...#\n";
    const OFFSET: &str = ".#..#\n.....\n.....\n.#..#\n.....\n";
    const SMALL: &str = ".....\n.....\n.##..\n.##..\n.....\n";
    const MIXED: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n";
    const NESTED: &str = "#..#\n.##.\n.##.\n#..#\n";
    const INNER: &str = "#...#\n.....\n..#.#\n.....\n#.#.#\n";
    const OVERLAP: &str = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n";
    const TWO_BLOCKS: &str = ".##..\n.##.#\n.....\n#.##.\n..##.\n";
    const LATTICE: &str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#\n";
    const FULL5: &str = "#####\n#####\n#####\n#####\n#####\n";

    const TILTED: &str = ".#...\n....#\n.....\n#....\n...#.\n";
    const DIAMOND: &str = "..#..\n.....\n#...#\n.....\n..#..\n";
    const WIDE_TILT: &str = "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n";
    const GRID3: &str = "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n";
    const TILTED_GRID: &str = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n";
    const FULL7: &str = "#######\n#######\n#######\n#######\n#######\n#######\n#######\n";

    #[test]
    fn part1_examples() {
        assert_eq!(p1(CORNERS), 1);
        assert_eq!(p1(OFFSET), 1);
        assert_eq!(p1(SMALL), 1);
        assert_eq!(p1(MIXED), 1);
        assert_eq!(p1(NESTED), 2);
        assert_eq!(p1(INNER), 2);
        assert_eq!(p1(OVERLAP), 2);
        assert_eq!(p1(TWO_BLOCKS), 2);
        assert_eq!(p1(LATTICE), 5);
        assert_eq!(p1(FULL5), 30);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(p2(CORNERS), 1);
        assert_eq!(p2(TILTED), 1);
        assert_eq!(p2(DIAMOND), 1);
        assert_eq!(p2(WIDE_TILT), 1);
        assert_eq!(p2(GRID3), 6);
        assert_eq!(p2(TILTED_GRID), 6);
        assert_eq!(p2(MIXED), 5);
        assert_eq!(p2(FULL7), 196);
    }
}
