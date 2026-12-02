use itertools::Itertools;
use std::collections::{BTreeMap, HashMap};

const DAY: u8 = 1;

fn part1(input: &str) -> u64 {
    input
        .lines()
        .map(|s| s.parse::<u64>().unwrap())
        .counts()
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .take(3)
        .map(|a| a.0)
        .product()
}

fn part2(input: &str) -> u64 {
    input
        .lines()
        .map(|s| s.parse::<u64>().unwrap())
        .counts()
        .into_iter()
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .take(3)
        .map(|a| a.0)
        .product()
}

fn main() {
    aoc::run(DAY, part1, part2);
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
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
