//! Day 2: a robot following repeating colored waypoints.
//!
//! Colors map to indices 0..6. Going from color `from` to the next waypoint
//! of color `to` costs `(to - from - 1) mod 6 + 1`, a value in 1..=6.
//!
//! Part 2 is greedy: always take the farthest available color. Once the
//! robot stands on a color, the farthest option is that same color again
//! (distance 6), so it uses up every remaining instruction of that color in
//! one go. Each loop iteration therefore empties one color, so the loop runs
//! at most 6 times whatever the input length: O(n) overall, for the counting.

use std::fs;

const INPUT_FILE: &str = "inputs/day02.txt";

const COLORS: &[u8] = b"roygbv";
const N: usize = COLORS.len();

fn color_index(c: u8) -> usize {
    COLORS
        .iter()
        .position(|&x| x == c)
        .unwrap_or_else(|| panic!("unknown color {:?}", c as char))
}

/// Distance to the next waypoint of color `to`, standing on color `from`.
fn distance(from: usize, to: usize) -> usize {
    (to + N - 1 - from) % N + 1
}

fn part1(input: &str) -> usize {
    let (_, total) = input
        .trim()
        .bytes()
        .map(color_index)
        .fold((0, 0), |(pos, total), next| {
            (next, total + distance(pos, next))
        });
    total
}

fn part2(input: &str) -> usize {
    let mut counts = [0; N];
    for c in input.trim().bytes() {
        counts[color_index(c)] += 1;
    }

    let mut pos = 0;
    let mut total = 0;
    // Farthest available color first: distance N (same color), then N-1, ...
    while let Some(d) = (1..=N).rev().find(|&d| counts[(pos + d) % N] > 0) {
        pos = (pos + d) % N;
        // The first instruction costs `d`, every other one of this color costs N.
        total += d + (counts[pos] - 1) * N;
        counts[pos] = 0;
    }
    total
}

fn main() {
    let input = fs::read_to_string(INPUT_FILE).expect("cannot read input");
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn part2_only_nearest_color_left() {
        assert_eq!(part2("o"), 1);
    }
}
