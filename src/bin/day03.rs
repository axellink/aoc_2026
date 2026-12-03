use std::{
    collections::{HashMap, HashSet},
    fs,
};

const INPUT_FILE: &str = "inputs/day03.txt";

fn solve1(input: &str) -> usize {
    let mut points: HashMap<usize, Vec<usize>> = HashMap::new();
    for (y, l) in input.lines().enumerate() {
        for (x, c) in l.chars().enumerate() {
            if c == '#' {
                points.entry(x).or_default().push(y);
            }
        }
    }

    let mut res = 0;
    for (x1, col) in points.iter() {
        for (i, y1) in col.iter().enumerate() {
            for y2 in &col[i + 1..] {
                let x2 = x1 + y2 - y1;
                if let Some(col2) = points.get(&x2)
                    && col2.binary_search(y1).is_ok()
                    && col2.binary_search(y2).is_ok()
                {
                    res += 1;
                }
            }
        }
    }
    res
}

fn solve2(input: &str) -> usize {
    let points: HashSet<(isize, isize)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, l)| {
            l.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(x, _)| (x as isize, y as isize))
        })
        .collect();

    points
        .iter()
        .map(|p1| {
            points
                .iter()
                .filter(|p2| {
                    let dx = p2.0 - p1.0;
                    let dy = p2.1 - p1.1;
                    let p3 = (p1.0 - dy, p1.1 + dx);
                    let p4 = (p3.0 + dx, p3.1 + dy);
                    dx > 0 && dy >= 0 && points.contains(&p3) && points.contains(&p4)
                })
                .count()
        })
        .sum()
}

fn main() -> std::io::Result<()> {
    let content = fs::read_to_string(INPUT_FILE)?;
    println!("{}", solve1(&content));
    println!("{}", solve2(&content));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXEMPLE1: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
    const EXEMPLE2: &str = "\
.##..
.##.#
.....
#.##.
..##.
";
    const EXEMPLE3: &str = "\
#####
#####
#####
#####
#####
";
    const EXEMPLE4: &str = "\
#...#
.....
.....
.....
#...#
";
    const EXEMPLE5: &str = "\
.#..#
.....
.....
.#..#
.....
";
    const EXEMPLE6: &str = "\
.....
.....
.##..
.##..
.....
";
    const EXEMPLE7: &str = "\
#..#
.##.
.##.
#..#
";
    const EXEMPLE8: &str = "\
#...#
.....
..#.#
.....
#.#.#
";
    const EXEMPLE9: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
    const EXEMPLE10: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";
    const EXEMPLE11: &str = "\
.#...
....#
.....
#....
...#.
";
    const EXEMPLE12: &str = "\
..#..
.....
#...#
.....
..#..
";
    const EXEMPLE13: &str = "\
....#..
.......
#......
.......
......#
.......
..#....
";
    const EXEMPLE14: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";
    const EXEMPLE15: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";
    const EXEMPLE16: &str = "\
#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn solve1_example() {
        assert_eq!(solve1(EXEMPLE1), 1);
        assert_eq!(solve1(EXEMPLE2), 2);
        assert_eq!(solve1(EXEMPLE3), 30);
        assert_eq!(solve1(EXEMPLE4), 1);
        assert_eq!(solve1(EXEMPLE5), 1);
        assert_eq!(solve1(EXEMPLE6), 1);
        assert_eq!(solve1(EXEMPLE7), 2);
        assert_eq!(solve1(EXEMPLE8), 2);
        assert_eq!(solve1(EXEMPLE9), 2);
        assert_eq!(solve1(EXEMPLE10), 5);
    }

    #[test]
    fn solve2_example() {
        assert_eq!(solve2(EXEMPLE4), 1);
        assert_eq!(solve2(EXEMPLE11), 1);
        assert_eq!(solve2(EXEMPLE12), 1);
        assert_eq!(solve2(EXEMPLE13), 1);
        assert_eq!(solve2(EXEMPLE14), 6);
        assert_eq!(solve2(EXEMPLE15), 6);
        assert_eq!(solve2(EXEMPLE1), 5);
        assert_eq!(solve2(EXEMPLE16), 196);
    }
}
