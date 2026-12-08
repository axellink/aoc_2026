#!/bin/bash
set -e

[ -z "$1" ] && exit

cat << EOF > src/bin/$1.rs
use std::fs;

const INPUT_FILE: &str = "inputs/$1.txt";

fn solve1(input: &str) -> usize {
    todo!()
}

fn solve2(input: &str) -> usize {
    todo!();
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

    const EXEMPLE1: &str = "";

    #[test]
    fn solve1_example() {
        assert_eq!(solve1(EXEMPLE1), 0);
    }

    #[test]
    fn solve2_example() {
        assert_eq!(solve2(EXEMPLE1), 1);
    }
}
EOF

touch inputs/$1.txt