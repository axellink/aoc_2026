//! Day 4: shortest repeating instruction list for damaged barcodes.
//!
//! The printer repeats `p` instructions, so position `i` of the barcode is
//! printed by instruction `i % p`. A period `p` works when every instruction
//! slot is asked for at most one known color; `?` accepts anything.
//!
//! The check is a single left-to-right pass that fills the `p` slots as it
//! goes and stops at the first conflict. Pairing positions with
//! `(0..p).cycle()` gives the slot index without any `%`, and
//! `Option::get_or_insert` does "remember the first color, compare the
//! others" in one call. Trying periods 1, 2, 3, ... and keeping the first that
//! fits costs O(k·L) for a barcode of length L with answer k: fast here, since
//! real answers are small and conflicts tend to show up early.
//!
//! Alternative considered: a period fails exactly when it divides the
//! distance between two different known colors. Those "conflict distances"
//! can be found for all distances at once with FFT-based correlations of the
//! six color masks, and each period then checked against its multiples, for
//! O(L log L) overall. That only pays off when answers are close to L, and it
//! needs a hand-written FFT (no crates here), so the simple scan wins.

use std::fs;

const INPUT_FILE: &str = "inputs/day04.txt";

/// Does repeating `period` instructions reproduce `code`?
fn fits(code: &[u8], period: usize) -> bool {
    let mut slots: Vec<Option<u8>> = vec![None; period];
    code.iter()
        .zip((0..period).cycle())
        .all(|(&c, slot)| c == b'?' || *slots[slot].get_or_insert(c) == c)
}

/// Fewest instructions needed to print `code` (0 for an empty barcode).
fn min_period(code: &[u8]) -> usize {
    (1..=code.len())
        .find(|&period| fits(code, period))
        .unwrap_or(0)
}

fn part1(input: &str) -> usize {
    input.lines().map(|line| min_period(line.as_bytes())).sum()
}

fn part2(input: &str) -> usize {
    let code: Vec<u8> = input.lines().flat_map(str::bytes).collect();
    min_period(&code)
}

fn main() {
    let input = fs::read_to_string(INPUT_FILE).expect("cannot read input");
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";

    const EXAMPLE2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn single_barcodes() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
            ("", 0),
        ];
        for (code, expected) in cases {
            assert_eq!(min_period(code.as_bytes()), expected, "barcode {code:?}");
        }
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), 16);
    }
}
