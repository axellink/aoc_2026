use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

const INPUT_FILE: &str = "inputs/day01.txt";

fn solve(input: &str) -> (u64, u64) {
    let mut ids_map: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.parse().unwrap();
        *ids_map.entry(id).or_insert(0) += 1;
    }
    let mut by_count: Vec<_> = ids_map.into_iter().collect();
    by_count.sort_by_key(|(id, count)| (Reverse(*count), *id));
    let res1 = by_count.iter().take(3).map(|(id, _)| *id).product();
    let res2 = by_count
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .product();
    (res1, res2)
}

fn main() -> std::io::Result<()> {
    let content = fs::read_to_string(INPUT_FILE)?;
    println!("{:?}", solve(&content));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn solve_example() {
        assert_eq!(solve(EXAMPLE), (186276, 193050));
    }
}
