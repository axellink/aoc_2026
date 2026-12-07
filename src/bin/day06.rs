use std::{
    collections::{HashMap, HashSet},
    fs,
};

const INPUT_FILE: &str = "inputs/day06.txt";

fn parse_input(input: &str) -> (HashMap<usize, HashSet<usize>>, Vec<usize>) {
    let lines: Vec<&str> = input.lines().collect();
    let mut points: HashMap<usize, HashSet<usize>> = HashMap::new();
    let mut corners_candidate = HashSet::new();

    for l in lines {
        let (id_str, connections_str) = l.split_once('-').unwrap();
        let id: usize = id_str.parse().unwrap();
        for connection_str in connections_str.split(',') {
            let connection: usize = connection_str.parse().unwrap();
            points.entry(id).or_default().insert(connection);
            points.entry(connection).or_default().insert(id);
            match points[&id].len() {
                2 => corners_candidate.insert(id),
                3 => corners_candidate.remove(&id),
                _ => true,
            };
            match points[&connection].len() {
                2 => corners_candidate.insert(connection),
                3 => corners_candidate.remove(&connection),
                _ => true,
            };
        }
    }

    if corners_candidate.len() != 4 {
        panic!("More than 4 corners !")
    }

    (points, corners_candidate.into_iter().collect())
}

fn solve1(input: &str) -> usize {
    let (points, corners) = parse_input(input);
    let mut corner = corners[0];
    let mut used_links: Vec<usize> = vec![];
    for _ in 0..points.len().isqrt() / 2 {
        used_links = points[&corner]
            .iter()
            .filter(|&p| !used_links.contains(p))
            .copied()
            .collect();
        corner = *points[&used_links[0]]
            .iter()
            .filter(|&p| points[&used_links[1]].contains(p) && *p != corner)
            .collect::<Vec<&usize>>()[0];
    }
    corner
}

fn apply_flip_rotate(grid_diff: (isize, isize), flag: usize) -> (isize, isize) {
    let mut res = grid_diff;
    if flag & 1 == 1 {
        // boolean to invert x and y
        res = (res.1, res.0);
    };
    if flag & 2 == 2 {
        // boolean to negate x
        res = (-res.0, res.1);
    };
    if flag & 4 == 4 {
        //boolean to negate y
        res = (res.0, -res.1);
    };
    res
}

fn solve2(
    input: &str,
    coord1: (usize, usize),
    coord2: (usize, usize),
    coord3: (usize, usize),
    id_seek: usize,
) -> (usize, usize) {
    let (points, corners) = parse_input(input);
    let corner = corners[0];
    let mut used_points: HashSet<usize> = HashSet::new();
    let side_size = points.len().isqrt();
    let mut grid: Vec<usize> = vec![0; points.len()];
    let mut points_to_coord: HashMap<usize, (usize, usize)> = HashMap::new();

    let mut cur_coord = (0, 0);
    grid[0] = corner;
    points_to_coord.insert(corner, cur_coord);
    used_points.insert(corner);
    let mut next_point = *points[&corner].iter().next().unwrap();
    for _ in 1..side_size {
        cur_coord.0 += 1;
        grid[cur_coord.1 * side_size + cur_coord.0] = next_point;
        points_to_coord.insert(next_point, cur_coord);
        used_points.insert(next_point);
        next_point = points[&next_point]
            .iter()
            .filter(|&p| !used_points.contains(p) && points[p].len() < 4)
            .copied()
            .collect::<Vec<usize>>()[0];
    } // first line done

    for line in 1..side_size {
        cur_coord.1 += 1;
        for _ in 0..side_size - 1 {
            grid[cur_coord.1 * side_size + cur_coord.0] = next_point;
            points_to_coord.insert(next_point, cur_coord);
            let tmp = next_point;
            next_point = points[&tmp]
                .iter()
                .filter(|&p| {
                    !used_points.contains(p) && points[p].iter().any(|q| used_points.contains(q))
                })
                .copied()
                .collect::<Vec<usize>>()[0];
            used_points.insert(tmp);
            match line % 2 {
                0 => cur_coord.0 += 1,
                1 => cur_coord.0 -= 1,
                _ => unreachable!(),
            };
        }
        grid[cur_coord.1 * side_size + cur_coord.0] = next_point;
        points_to_coord.insert(next_point, cur_coord);
        used_points.insert(next_point);
        if line != side_size - 1 {
            next_point = points[&next_point]
                .iter()
                .filter(|&p| !used_points.contains(p))
                .copied()
                .collect::<Vec<usize>>()[0];
        } // on last line, this is the last point, so no next available
    }

    let grid_diff_1_2 = (
        points_to_coord[&2].0 as isize - points_to_coord[&1].0 as isize,
        points_to_coord[&2].1 as isize - points_to_coord[&1].1 as isize,
    );
    let grid_diff_1_3 = (
        points_to_coord[&3].0 as isize - points_to_coord[&1].0 as isize,
        points_to_coord[&3].1 as isize - points_to_coord[&1].1 as isize,
    );
    let grid_diff_1_seek = (
        points_to_coord[&id_seek].0 as isize - points_to_coord[&1].0 as isize,
        points_to_coord[&id_seek].1 as isize - points_to_coord[&1].1 as isize,
    );

    let rotate_flip = (0..8_usize)
        .into_iter()
        .find(|&i| {
            let tmp_grid_diff_1_2 = apply_flip_rotate(grid_diff_1_2, i);
            let tmp_grid_diff_1_3 = apply_flip_rotate(grid_diff_1_3, i);
            (
                coord1.0.strict_add_signed(tmp_grid_diff_1_2.0),
                coord1.1.strict_add_signed(tmp_grid_diff_1_2.1),
            ) == (coord2)
                && (
                    coord1.0.strict_add_signed(tmp_grid_diff_1_3.0),
                    coord1.1.strict_add_signed(tmp_grid_diff_1_3.1),
                ) == (coord3)
        })
        .unwrap();

    let tmp_griff_1_seek = apply_flip_rotate(grid_diff_1_seek, rotate_flip);
    (
        coord1.0.strict_add_signed(tmp_griff_1_seek.0),
        coord1.1.strict_add_signed(tmp_griff_1_seek.1),
    )
}

fn main() -> std::io::Result<()> {
    let content = fs::read_to_string(INPUT_FILE)?;
    println!("{}", solve1(&content));
    let (x, y) = solve2(&content, (47, 30), (29, 59), (56, 35), 2026);
    println!("{x},{y}");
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
        assert_eq!(solve2(EXEMPLE1, (11, 20), (10, 22), (12, 20), 7), (12, 22));
        assert_eq!(solve2(EXEMPLE2, (10, 15), (10, 16), (9, 16), 9), (9, 18));
    }
}
