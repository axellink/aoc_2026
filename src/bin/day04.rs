use std::fs;

const INPUT_FILE: &str = "inputs/day04.txt";

fn check_size(s: &str, size: usize) -> bool {
    let s_slice = s.as_bytes();
    (0..size).all(|offset| {
        let mut filtered_col = s_slice
            .iter()
            .skip(offset)
            .step_by(size)
            .filter(|&&c| c != b'?');
        filtered_col
            .next()
            .is_none_or(|&first| filtered_col.all(|&other| other == first))
    })
}

fn min_ops(s: &str) -> usize {
    (1..s.len())
        .find(|&size| check_size(s, size))
        .unwrap_or(s.len())
}

fn solve1(input: &str) -> usize {
    input.lines().map(min_ops).sum()
}

fn solve2(input: &str) -> usize {
    min_ops(&input.lines().collect::<String>())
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

    const EXEMPLE1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const EXEMPLE2: &str = "\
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
    fn solve1_example() {
        assert_eq!(solve1(EXEMPLE1), 16);
    }

    #[test]
    fn solve2_example() {
        assert_eq!(solve2(EXEMPLE2), 16);
    }

    #[test]
    fn min_ops_test() {
        assert_eq!(min_ops("rgbrgbrgbr"), 3);
        assert_eq!(min_ops("?rv"), 2);
        assert_eq!(min_ops("o??v???y"), 5);
        assert_eq!(min_ops("??bg?v??"), 4);
        assert_eq!(min_ops("??b?????"), 1);
        assert_eq!(min_ops("???"), 1);
    }
}
