use std::cmp::max;

use itertools::Itertools;

const DAY: u8 = 3;

fn part1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|s| s.chars().into_iter().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>()
        .iter()
        .enumerate()
        .map(move |(row_i, row)| {
            row.into_iter().enumerate().filter_map(move |(col_i, c)| {
                if *c == '#' {
                    Some((1..row.len()).map(move |delta| {
                        if delta <= max(row.len() - row_i, row.len() - col_i) {
                            Vec::from([
                                (delta, row_i, col_i),
                                (delta, row_i + delta, col_i),
                                (delta, row_i, col_i + delta),
                                (delta, row_i + delta, col_i + delta),
                            ])
                        } else {
                            Vec::from([(delta, row_i, col_i)])
                        }
                    }))
                } else {
                    None
                }
            })
        })
        .flatten()
        .flatten()
        .flatten()
        .counts()
        .into_iter()
        .filter(|(_, v)| *v == 4)
        .count()
}

fn part2(input: &str) -> usize {
    input
        .trim()
        .lines()
        .enumerate()
        .map(move |(row_i, row)| {
            let input_flat = input.chars().filter(|c| *c != '\n').collect::<Vec<char>>();
            row.chars().enumerate().filter_map(move |(col_i, c)| {
                if c == '#' {
                    Some(
                        (row_i..row.len())
                            .cartesian_product(0..=col_i)
                            .filter_map(|(row_j, col_j)| {
                                if input_flat[row_j * row.len() + col_j] == '#'
                                    && (row_i, col_i) < (row_j, col_j)
                                {
                                    Some(((row_i, col_i), (row_j, col_j)))
                                } else {
                                    None
                                }
                            })
                            .collect::<Vec<((usize, usize), (usize, usize))>>(),
                    )
                } else {
                    None
                }
            })
        })
        .flatten()
        .flatten()
        .map(|(p1, p2)| {
            let row_delta = p2.0 - p1.0;
            let col_delta = p1.1 - p2.1;
            [
                (p1, p2),
                (
                    (p1.0 + col_delta, p1.1 + row_delta),
                    (p2.0 + col_delta, p2.1 + row_delta),
                ),
            ]
            .into_iter()
            .sorted()
            .collect::<Vec<((usize, usize), (usize, usize))>>()
        })
        .flatten()
        .counts()
        .into_iter()
        .filter(|(_, v)| *v == 2)
        .count()
}

fn main() {
    aoc::run(DAY, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 91);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 196);
    }
}
