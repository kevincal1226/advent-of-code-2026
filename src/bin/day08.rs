use cached::cached;
use itertools::Itertools;

const DAY: u8 = 8;

fn part1(input: &str) -> u64 {
    let (Err(mut seed), Ok(start), Ok(length)) = input
        .lines()
        .map(|s| s.parse::<usize>().or(Err(s.chars().collect_vec())))
        .collect_tuple()
        .unwrap()
    else {
        panic!()
    };

    for i in 0.. {
        if seed.len() <= start + length {
            let len = seed.len();
            seed.extend_from_within(i..i + i + 1);
            seed[len..].reverse();
        } else {
            break;
        }
    }

    println!(
        "{:?}",
        seed[start - 1..start - 1 + length]
            .into_iter()
            .collect::<String>()
    );

    69
}

fn part2(input: &str) -> u64 {
    let (Err(mut seed), Ok(start), Ok(length)) = input
        .lines()
        .map(|s| s.parse::<usize>().or(Err(s.chars().collect_vec())))
        .collect_tuple()
        .unwrap()
    else {
        panic!()
    };

    #[cached(max_size = 1_000_000)]
    fn dicks(index: usize, s: &Vec<char>) -> char {
        if index < s.len() { s[index] } else { 'a' }
    }

    69
}

fn main() {
    aoc::run(DAY, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
abcde
60
8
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
