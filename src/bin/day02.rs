use itertools::Itertools;
use tap::Pipe;

const DAY: u8 = 2;

const ORDERING: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const OPTIMAL_ORDERING: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn part1(input: &str) -> u64 {
    input
        .trim()
        .chars()
        .fold(('r', 0), |acc, c| {
            let start = ORDERING.iter().position(|a| *a == acc.0).unwrap();
            let end = ORDERING.iter().position(|a| *a == c).unwrap();

            (
                c,
                acc.1 + if end <= start { ORDERING.len() } else { 0 } + end - start,
            )
        })
        .1 as u64
}

fn part2(input: &str) -> u64 {
    input
        .trim()
        .chars()
        .sorted_by(|a, b| {
            OPTIMAL_ORDERING
                .iter()
                .position(|c| *c == *a)
                .unwrap()
                .cmp(&OPTIMAL_ORDERING.iter().position(|c| *c == *b).unwrap())
        })
        .collect::<String>()
        .pipe_as_ref(part1)
}

fn main() {
    aoc::run(DAY, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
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
