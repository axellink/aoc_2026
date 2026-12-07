use regex::Regex;
use std::{collections::HashSet, fs};

const INPUT_FILE: &str = "inputs/day05.txt";

#[derive(PartialEq, Debug, Clone, Copy)]
enum OpType {
    Append,
    Mult,
    Div,
    Replace,
    Oct,
    Bksp,
}

#[derive(PartialEq, Debug, Clone, Copy)]
struct Op {
    a: usize,
    b: usize,
    op: OpType,
}

impl Op {
    fn apply(&self, num: usize) -> usize {
        match self.op {
            OpType::Append => num * 10 + self.a,
            OpType::Mult => num * self.a,
            OpType::Div => num / self.a,
            OpType::Replace => num
                .to_string()
                .replace(&self.a.to_string(), &self.b.to_string())
                .parse()
                .unwrap(),
            OpType::Oct => format!("{num:o}").parse().unwrap(),
            OpType::Bksp => num / 10,
        }
    }
}

fn parse(op: &str) -> Op {
    let re_append = Regex::new("\\[(\\d)\\]").unwrap();
    let re_mult = Regex::new("\\[\\*(\\d)\\]").unwrap();
    let re_div = Regex::new("\\[/(\\d)\\]").unwrap();
    let re_replace = Regex::new("\\[(\\d)->(\\d)\\]").unwrap();
    let re_oct = Regex::new("\\[oct\\]").unwrap();
    let re_bksp = Regex::new("\\[bksp\\]").unwrap();

    if let Some(x) = re_append.captures(op) {
        let parsed_x: &usize = &x[1].parse().unwrap();
        Op {
            a: *parsed_x,
            b: 0,
            op: OpType::Append,
        }
    } else if let Some(x) = re_mult.captures(op) {
        let parsed_x: &usize = &x[1].parse().unwrap();
        Op {
            a: *parsed_x,
            b: 0,
            op: OpType::Mult,
        }
    } else if let Some(x) = re_div.captures(op) {
        let parsed_x: &usize = &x[1].parse().unwrap();
        Op {
            a: *parsed_x,
            b: 0,
            op: OpType::Div,
        }
    } else if let Some(x) = re_replace.captures(op) {
        let parsed_a: &usize = &x[1].parse().unwrap();
        let parsed_b: &usize = &x[2].parse().unwrap();
        Op {
            a: *parsed_a,
            b: *parsed_b,
            op: OpType::Replace,
        }
    } else if re_oct.find(op).is_some() {
        Op {
            a: 0,
            b: 0,
            op: OpType::Oct,
        }
    } else if re_bksp.find(op).is_some() {
        Op {
            a: 0,
            b: 0,
            op: OpType::Bksp,
        }
    } else {
        panic!()
    }
}

fn parse_all(input: &str) -> Vec<Op> {
    input.split(' ').map(parse).collect()
}

fn iterative_combinate(ops: &[Op], max_depth: isize, limit: usize) -> HashSet<usize> {
    let mut cur_depth: isize = 0;
    let mut old_num: HashSet<usize> = HashSet::new();
    let mut new_num: HashSet<usize> = HashSet::from([0]);
    while max_depth < 0 || cur_depth < max_depth {
        new_num = new_num
            .iter()
            .flat_map(|&num| ops.iter().map(move |&op| op.apply(num)))
            .filter(|num| *num < limit && !old_num.contains(num))
            .collect();
        if new_num.is_empty() {
            break;
        }
        cur_depth += 1;
        old_num.extend(new_num.clone());
    }
    old_num
}

fn solve1(input: &str) -> usize {
    let ops = parse_all(input);
    iterative_combinate(&ops, 3, 10000).into_iter().sum()
}

fn solve2(input: &str) -> usize {
    let ops = parse_all(input);
    iterative_combinate(&ops, -1, 10000).into_iter().sum()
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
        assert_eq!(
            *exemple.get(0).unwrap(),
            Op {
                a: 9,
                b: 0,
                op: OpType::Append
            }
        );
        assert_eq!(
            *exemple.get(1).unwrap(),
            Op {
                a: 9,
                b: 0,
                op: OpType::Mult
            }
        );
        assert_eq!(
            *exemple.get(2).unwrap(),
            Op {
                a: 2,
                b: 0,
                op: OpType::Div
            }
        );
        assert_eq!(
            *exemple.get(3).unwrap(),
            Op {
                a: 1,
                b: 9,
                op: OpType::Replace
            }
        );
        assert_eq!(
            *exemple.get(4).unwrap(),
            Op {
                a: 0,
                b: 0,
                op: OpType::Oct
            }
        );
        assert_eq!(
            *exemple.get(5).unwrap(),
            Op {
                a: 0,
                b: 0,
                op: OpType::Bksp
            }
        );
    }

    #[test]
    fn test_apply() {
        let exemple = parse_all(EXEMPLE1);
        assert_eq!(exemple.get(0).unwrap().apply(2), 29);
        assert_eq!(exemple.get(0).unwrap().apply(0), 9);
        assert_eq!(exemple.get(1).unwrap().apply(2), 18);
        assert_eq!(exemple.get(1).unwrap().apply(0), 0);
        assert_eq!(exemple.get(2).unwrap().apply(13), 6);
        assert_eq!(exemple.get(2).unwrap().apply(0), 0);
        assert_eq!(exemple.get(3).unwrap().apply(101), 909);
        assert_eq!(exemple.get(3).unwrap().apply(0), 0);
        assert_eq!(exemple.get(4).unwrap().apply(123), 173);
        assert_eq!(exemple.get(4).unwrap().apply(0), 0);
        assert_eq!(exemple.get(5).unwrap().apply(758), 75);
        assert_eq!(exemple.get(5).unwrap().apply(0), 0);
    }
}
