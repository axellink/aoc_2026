use std::{
    collections::{HashMap, HashSet},
    fmt, fs,
    ops::{Add, AddAssign, Sub},
};

const INPUT_FILE: &str = "inputs/day06.txt";

#[derive(PartialEq, Clone, Copy, Eq, Debug)]
struct Point {
    x: isize,
    y: isize,
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

const DOWN: Point = Point { x: 0, y: 1 };
const RIGHT: Point = Point { x: 1, y: 0 };

fn parse_input(input: &str) -> (HashMap<usize, HashSet<usize>>, usize) {
    let mut lights: HashMap<usize, HashSet<usize>> = HashMap::new();

    for l in input.lines() {
        let (id_str, connections_str) = l.split_once('-').unwrap();
        let id: usize = id_str.parse().unwrap();
        for connection_str in connections_str.split(',') {
            let connection: usize = connection_str.parse().unwrap();
            lights.entry(id).or_default().insert(connection);
            lights.entry(connection).or_default().insert(id);
        }
    }

    let corner = lights
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(id, _)| id)
        .min()
        .copied()
        .expect("No corner found ???");

    (lights, corner)
}

fn solve1(input: &str) -> usize {
    let (lights, mut corner) = parse_input(input);
    let mut used_lights: Vec<usize> = vec![];
    for _ in 0..lights.len().isqrt() / 2 {
        used_lights = lights[&corner]
            .iter()
            .filter(|&p| !used_lights.contains(p))
            .copied()
            .collect();
        corner = lights[&used_lights[0]]
            .iter()
            .find(|&p| lights[&used_lights[1]].contains(p) && *p != corner)
            .copied()
            .expect("No corner found");
    }
    corner
}

fn apply_flip_rotate(grid_diff: Point, flag: usize) -> Point {
    let mut res = grid_diff;
    if flag & 1 == 1 {
        // boolean to invert x and y
        (res.x, res.y) = (res.y, res.x);
    };
    if flag & 2 == 2 {
        // boolean to negate x
        res.x *= -1;
    };
    if flag & 4 == 4 {
        // boolean to negate y
        res.y *= -1;
    };
    res
}

fn solve2(input: &str, references: [Point; 3], target: usize) -> Point {
    let (lights, corner) = parse_input(input);
    let side_size = lights.len().isqrt();
    let mut lights_to_coord: HashMap<usize, Point> = HashMap::new();

    let mut used_lights: HashSet<usize> = HashSet::new();
    let mut cur_line: Vec<usize> = vec![corner];
    let mut cur_point = Point { x: 0, y: 0 };
    lights_to_coord.insert(corner, cur_point);
    used_lights.insert(corner);
    cur_point += RIGHT;
    let mut next_light = *lights[&corner].iter().next().unwrap();
    for _ in 1..side_size {
        lights_to_coord.insert(next_light, cur_point);
        used_lights.insert(next_light);
        cur_line.push(next_light);
        next_light = lights[&next_light]
            .iter()
            .find(|&p| !used_lights.contains(p) && lights[p].len() < 4)
            .copied()
            .expect("No next light found");
        cur_point += RIGHT;
    } // first line done

    for _ in 1..side_size {
        let mut next_line = Vec::with_capacity(side_size);
        for &id in &cur_line {
            let new_light = lights[&id]
                .iter()
                .find(|&p| !used_lights.contains(p))
                .copied()
                .expect("No next light found");
            used_lights.insert(new_light);
            next_line.push(new_light);
            lights_to_coord.insert(new_light, lights_to_coord[&id] + DOWN);
        }
        cur_line = next_line;
    }

    let grid_diff_1_2 = lights_to_coord[&2] - lights_to_coord[&1];
    let grid_diff_1_3 = lights_to_coord[&3] - lights_to_coord[&1];
    let grid_diff_1_target = lights_to_coord[&target] - lights_to_coord[&1];

    let rotate_flip = (0..8)
        .find(|&i| {
            let rot_grid_diff_1_2 = apply_flip_rotate(grid_diff_1_2, i);
            let rot_grid_diff_1_3 = apply_flip_rotate(grid_diff_1_3, i);
            references[0] + rot_grid_diff_1_2 == references[1]
                && references[0] + rot_grid_diff_1_3 == references[2]
        })
        .expect("No orientation match");

    let rot_grid_diff_1_target = apply_flip_rotate(grid_diff_1_target, rotate_flip);
    references[0] + rot_grid_diff_1_target
}

fn main() -> std::io::Result<()> {
    let content = fs::read_to_string(INPUT_FILE)?;
    println!("{}", solve1(&content));
    let references = [
        Point { x: 47, y: 30 },
        Point { x: 29, y: 59 },
        Point { x: 56, y: 35 },
    ];
    println!("{}", solve2(&content, references, 2026));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXEMPLE1: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    const EXEMPLE2: &str = "\
1-2
2-7
7-4
4-5
6-1,3
3-2,8
8-7,9
9-4,10
10-5
11-6,12
12-3,50
50-8,14
14-9,15
15-10
16-11,17
17-12,18
18-50,19
19-14,20
20-15
21-16,22
22-17,23
23-18,24
24-19,25
25-20";

    #[test]
    fn solve1_example() {
        assert_eq!(solve1(EXEMPLE1), 6);
        assert_eq!(solve1(EXEMPLE2), 50);
    }

    #[test]
    fn solve2_example() {
        let references1 = [
            Point { x: 11, y: 20 },
            Point { x: 10, y: 22 },
            Point { x: 12, y: 20 },
        ];
        let res1 = Point { x: 12, y: 22 };
        let references2 = [
            Point { x: 10, y: 15 },
            Point { x: 10, y: 16 },
            Point { x: 9, y: 16 },
        ];
        let res2 = Point { x: 9, y: 18 };
        assert_eq!(solve2(EXEMPLE1, references1, 7), res1);
        assert_eq!(solve2(EXEMPLE2, references2, 9), res2);
    }
}
