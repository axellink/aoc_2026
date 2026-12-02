//! Day 1: the three most / least common IDs.
//!
//! Count occurrences, then sort the distinct IDs by `(count, id)` once:
//! the least common end up at the front, the most common at the back.
//! Having the id in the sort key makes ties deterministic.

use std::collections::HashMap;
use std::fs;

const INPUT_FILE: &str = "inputs/day01.txt";

/// Distinct IDs as `(count, id)`, sorted ascending.
fn sorted_by_count(input: &str) -> Vec<(usize, u64)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for token in input.split_ascii_whitespace() {
        let id = token.parse().expect("invalid ID");
        *counts.entry(id).or_default() += 1;
    }

    let mut by_count: Vec<_> = counts.into_iter().map(|(id, n)| (n, id)).collect();
    by_count.sort_unstable();
    by_count
}

fn part1(input: &str) -> u64 {
    sorted_by_count(input)
        .iter()
        .rev()
        .take(3)
        .map(|&(_, id)| id)
        .product()
}

fn part2(input: &str) -> u64 {
    sorted_by_count(input)
        .iter()
        .take(3)
        .map(|&(_, id)| id)
        .product()
}

fn main() {
    let input = fs::read_to_string(INPUT_FILE).expect("cannot read input");
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57 57 55 57 76 78 57 45 43 78 43 76 43 78 57 45 57 76 43 43 76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
