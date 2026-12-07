use std::{collections::HashSet, fs};

const INPUT_FILE: &str = "inputs/day05.txt";

#[derive(PartialEq, Debug, Clone, Copy)]
enum Op {
    Append(usize),
    Mult(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl Op {
    fn apply(&self, num: usize) -> usize {
        match self {
            Op::Append(a) => num * 10 + a,
            Op::Mult(a) => num * a,
            Op::Div(a) => num / a,
            Op::Replace(a, b) => num
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Op::Oct => format!("{num:o}").parse().unwrap(),
            Op::Bksp => num / 10,
        }
    }
}

fn parse(op: &str) -> Op {
    let o = op.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
    if o == "bksp" {
        Op::Bksp
    } else if o == "oct" {
        Op::Oct
    } else if let Some(n) = o.strip_prefix('*') {
        Op::Mult(n.parse().unwrap())
    } else if let Some(n) = o.strip_prefix('/') {
        Op::Div(n.parse().unwrap())
    } else if let Some((n, m)) = o.split_once("->") {
        Op::Replace(n.parse().unwrap(), m.parse().unwrap())
    } else {
        Op::Append(o.parse().unwrap())
    }
}

fn parse_all(input: &str) -> Vec<Op> {
    input.split_whitespace().map(parse).collect()
}

fn iterative_combinate(
    ops: &[Op],
    max_depth: Option<usize>,
    limit: Option<usize>,
) -> HashSet<usize> {
    let mut cur_depth = 0;
    let mut visited: HashSet<usize> = HashSet::from([0]);
    let mut frontier: HashSet<usize> = HashSet::from([0]);
    while max_depth.is_none_or(|n| cur_depth < n) {
        frontier = frontier
            .iter()
            .flat_map(|&num| ops.iter().map(move |&op| op.apply(num)))
            .filter(|num| limit.is_none_or(|n| *num < n) && !visited.contains(num))
            .collect();
        if frontier.is_empty() {
            break;
        }
        cur_depth += 1;
        visited.extend(&frontier);
    }
    visited
}

fn solve1(input: &str) -> usize {
    let ops = parse_all(input);
    iterative_combinate(&ops, Some(3), None).into_iter().sum()
}

fn solve2(input: &str) -> usize {
    let ops = parse_all(input);
    iterative_combinate(&ops, None, Some(10000))
        .into_iter()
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

    const EXEMPLE1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn solve1_example() {
        assert_eq!(solve1(EXEMPLE1), 4268);
    }

    #[test]
    fn solve2_example() {
        assert_eq!(solve2(EXEMPLE1), 35332647);
    }

    #[test]
    fn test_parser() {
        let exemple = parse_all(EXEMPLE1);
        assert_eq!(exemple[0], Op::Append(9));
        assert_eq!(exemple[1], Op::Mult(9));
        assert_eq!(exemple[2], Op::Div(2));
        assert_eq!(exemple[3], Op::Replace(1, 9));
        assert_eq!(exemple[4], Op::Oct);
        assert_eq!(exemple[5], Op::Bksp);
    }

    #[test]
    fn test_apply() {
        let exemple = parse_all(EXEMPLE1);
        assert_eq!(exemple[0].apply(2), 29);
        assert_eq!(exemple[0].apply(0), 9);
        assert_eq!(exemple[1].apply(2), 18);
        assert_eq!(exemple[1].apply(0), 0);
        assert_eq!(exemple[2].apply(13), 6);
        assert_eq!(exemple[2].apply(0), 0);
        assert_eq!(exemple[3].apply(101), 909);
        assert_eq!(exemple[3].apply(0), 0);
        assert_eq!(exemple[4].apply(123), 173);
        assert_eq!(exemple[4].apply(0), 0);
        assert_eq!(exemple[5].apply(758), 75);
        assert_eq!(exemple[5].apply(0), 0);
    }
}
