//! Day 5: every number a fancy microwave can display.
//!
//! The screen value is the state and each button is an edge, so both parts
//! are "which states can I reach from 0?".
//!
//! Part 1 caps the number of presses, so it walks the graph layer by layer
//! (BFS): `frontier` holds the numbers first reached at the current depth, and
//! `seen.insert` both deduplicates and marks them. Only a few hundred values
//! exist, so a `HashSet` is fine, and it needs no assumption about how big
//! numbers get without the screen limit.
//!
//! Part 2 caps the value instead (at most four digits), so the whole state
//! space is 0..10_000. Depth no longer matters, only reachability, so a plain
//! stack (DFS) does the same job as a queue, and a `Vec<bool>` of 10_000 slots
//! replaces the hash set: no hashing, one array index per check.
//! O(10_000 × buttons) presses in the worst case.
//!
//! Presses never go through strings. `oct` and `A->B` are both "read the
//! digits in some base, maybe change each one, write them back in base 10",
//! so a single `rewrite_digits` helper does both with integer arithmetic.
//! Parsing goes through `FromStr`, so `"[oct]".parse::<Button>()` works and
//! bad input becomes an error message instead of a panic deep in the code.

use std::{collections::HashSet, fs, str::FromStr};

const INPUT_FILE: &str = "inputs/day05.txt";

/// Part 2's screen shows at most four digits: values must stay below this.
const SCREEN_LIMIT: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    /// Replace every digit `.0` with digit `.1`.
    Replace(usize, usize),
    Oct,
    Backspace,
}

use Button::*;

impl Button {
    /// The value after pressing this button on `n` (`None` for division by 0).
    fn press(self, n: usize) -> Option<usize> {
        Some(match self {
            // n = 0 needs no special case: 0 * 10^k + a == a.
            Append(a) => n * 10usize.pow(digit_count(a)) + a,
            Mul(a) => n * a,
            Div(a) => n.checked_div(a)?,
            Replace(from, to) => rewrite_digits(n, 10, |d| if d == from { to } else { d }),
            Oct => rewrite_digits(n, 8, |d| d),
            Backspace => n / 10,
        })
    }
}

fn digit_count(n: usize) -> u32 {
    n.checked_ilog10().unwrap_or(0) + 1
}

/// Reads `n`'s digits in base `base`, maps each one, and writes them back in
/// base 10. The loop runs at least once, so 0 counts as the single digit "0",
/// which is what lets `[0->8]` turn 0 into 8.
fn rewrite_digits(mut n: usize, base: usize, map: impl Fn(usize) -> usize) -> usize {
    let (mut out, mut place) = (0, 1);
    loop {
        out += map(n % base) * place;
        place *= 10;
        n /= base;
        if n == 0 {
            return out;
        }
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(token: &str) -> Result<Self, Self::Err> {
        let inner = token
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .ok_or_else(|| format!("not a button: {token:?}"))?;
        let number = |s: &str| {
            s.parse::<usize>()
                .map_err(|e| format!("bad number in {token:?}: {e}"))
        };
        let digit = |s: &str| {
            number(s).and_then(|d| match d {
                0..=9 => Ok(d),
                _ => Err(format!("replace needs single digits: {token:?}")),
            })
        };

        Ok(if inner == "oct" {
            Oct
        } else if inner == "bksp" {
            Backspace
        } else if let Some(a) = inner.strip_prefix('*') {
            Mul(number(a)?)
        } else if let Some(a) = inner.strip_prefix('/') {
            Div(number(a)?)
        } else if let Some((from, to)) = inner.split_once("->") {
            Replace(digit(from)?, digit(to)?)
        } else {
            Append(number(inner)?)
        })
    }
}

/// `collect` can build a `Result<Vec<_>, _>`: it stops at the first error.
fn parse(input: &str) -> Result<Vec<Button>, String> {
    input.split_whitespace().map(str::parse).collect()
}

fn part1(buttons: &[Button]) -> usize {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..3 {
        frontier = frontier
            .iter()
            .flat_map(|&n| buttons.iter().filter_map(move |b| b.press(n)))
            // `insert` returns false for a number seen before: dedup + mark.
            .filter(|&n| seen.insert(n))
            .collect();
    }
    seen.iter().sum()
}

fn part2(buttons: &[Button]) -> usize {
    let mut seen = vec![false; SCREEN_LIMIT];
    seen[0] = true;
    let mut stack = vec![0];
    while let Some(n) = stack.pop() {
        for next in buttons.iter().filter_map(|b| b.press(n)) {
            // A press that would overflow the screen does nothing, and
            // "nothing" leads back to `n`, which is already seen.
            if next < SCREEN_LIMIT && !seen[next] {
                seen[next] = true;
                stack.push(next);
            }
        }
    }
    (0..SCREEN_LIMIT).filter(|&n| seen[n]).sum()
}

fn main() -> Result<(), String> {
    let input = fs::read_to_string(INPUT_FILE).map_err(|e| format!("{INPUT_FILE}: {e}"))?;
    let buttons = parse(&input)?;
    println!("{}", part1(&buttons));
    println!("{}", part2(&buttons));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    fn press(token: &str, n: usize) -> usize {
        token.parse::<Button>().unwrap().press(n).unwrap()
    }

    #[test]
    fn presses_from_the_puzzle_text() {
        let cases = [
            ("[3]", 0, 3),
            ("[3]", 3, 33),
            ("[*11]", 0, 0),
            ("[*11]", 123, 1353),
            ("[/7]", 118, 16),
            ("[/7]", 16, 2),
            ("[1->8]", 101, 808),
            ("[0->8]", 0, 8),
            ("[1->0]", 10, 0),
            ("[oct]", 123, 173),
            ("[oct]", 173, 255),
            ("[oct]", 0, 0),
            ("[bksp]", 26, 2),
            ("[bksp]", 2, 0),
            ("[bksp]", 0, 0),
            ("[12]", 3, 312),
        ];
        for (token, before, after) in cases {
            assert_eq!(press(token, before), after, "{token} on {before}");
        }
    }

    #[test]
    fn bad_buttons_are_errors() {
        assert!("oct".parse::<Button>().is_err());
        assert!("[*x]".parse::<Button>().is_err());
        assert!("[12->3]".parse::<Button>().is_err());
        assert_eq!("[/0]".parse::<Button>().unwrap().press(5), None);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE).unwrap()), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE).unwrap()), 35332647);
    }
}
