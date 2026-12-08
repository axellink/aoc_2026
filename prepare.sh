#!/bin/bash
# Prepare a new day: ./prepare.sh 7  (or ./prepare.sh day07)
set -euC # -C (noclobber): `>` refuses to overwrite an existing file

if [ $# -ne 1 ]; then
    echo "usage: $0 <day number>" >&2
    exit 1
fi

n=${1#day} # accept both "7" and "day07"
if ! [[ $n =~ ^[0-9]+$ ]]; then
    echo "not a day number: $1" >&2
    exit 1
fi
# 10# forces base 10: otherwise "08" and "09" are read as invalid octal.
day=$(printf "day%02d" "$((10#$n))")
src="src/bin/$day.rs"

if [ -e "$src" ]; then
    echo "$src already exists, not touching it" >&2
    exit 1
fi

cat << EOF > "$src"
use std::fs;

const INPUT_FILE: &str = "inputs/$day.txt";

fn solve1(input: &str) -> usize {
    todo!()
}

fn solve2(input: &str) -> usize {
    todo!()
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

mkdir -p inputs
touch "inputs/$day.txt"
echo "created $src and inputs/$day.txt"
