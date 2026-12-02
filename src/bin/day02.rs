use std::fs;

const INPUT_FILE: &str = "inputs/day02.txt";

const COLORS: &str = "roygbv";
const N: usize = COLORS.len();

fn solve1(input: &str) -> usize {
    let mut res = 0;
    let mut curr_pos = 0;
    for next in input.trim().chars() {
        let next_pos = COLORS.find(next).unwrap();
        res += (next_pos + N - 1 - curr_pos) % N + 1;
        curr_pos = next_pos;
    }
    res
}

fn solve2(input: &str) -> usize {
    let trimmed_input = input.trim();
    let mut instr_remain: [usize; N] = [0; N];
    for c in trimmed_input.chars() {
        instr_remain[COLORS.find(c).unwrap()] += 1;
    }

    let mut res = 0;
    let mut curr_instr = 0;
    for _ in 0..trimmed_input.chars().count() {
        // Look for furthest letter in remaining instructions
        let dist = (1..=N)
            .rev()
            .find(|&d| instr_remain[(curr_instr + d) % N] > 0)
            .expect("No instruction left while looping");
        res += dist;
        curr_instr = (curr_instr + dist) % N;
        instr_remain[curr_instr] -= 1;
    }
    res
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

    const EXAMPLE1: &str = "obbvb";
    const EXAMPLE2: &str = "roygbv";
    const EXAMPLE3: &str = "vbgyor";
    const EXAMPLE4: &str = "vvvvvv";

    #[test]
    fn solve1_example() {
        assert_eq!(solve1(EXAMPLE1), 16);
        assert_eq!(solve1(EXAMPLE2), 11);
        assert_eq!(solve1(EXAMPLE3), 30);
        assert_eq!(solve1(EXAMPLE4), 35);
    }

    #[test]
    fn solve2_example() {
        assert_eq!(solve2("rybryb"), 32);
        assert_eq!(solve2("vrvbvg"), 33);
        assert_eq!(solve2("groovyyoyo"), 55);
        assert_eq!(solve2("roygbvroygbvroygbv"), 103);
        assert_eq!(solve2("o"), 1);
    }
}
