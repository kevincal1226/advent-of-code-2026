use std::{collections::HashSet, convert::identity, iter::repeat_n};

use itertools::Itertools;
use tap::Pipe;

const DAY: u8 = 5;

#[derive(Clone, Debug)]
enum Operation {
    Backspace,
    Oct,
    Map(String, String),
    Append(usize),
    Multiply(usize),
    Divide(usize),
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|line| line.as_bytes().to_vec())
        .map(|line| match line {
            line if line.contains(&b'b') => Operation::Backspace,
            line if line.contains(&b'o') => Operation::Oct,
            line if line.contains(&b'*') => Operation::Multiply((line[1] - b'0') as usize),
            line if line.contains(&b'/') => Operation::Divide((line[1] - b'0') as usize),
            line if line.contains(&b'>') => {
                Operation::Map((line[0] - b'0').to_string(), (line[3] - b'0').to_string())
            }
            _ => Operation::Append((line[0] - b'0') as usize),
        })
        .pipe(|it| repeat_n(it, 3))
        .multi_cartesian_product()
        .map(move |seq| {
            seq.into_iter().fold(0, |acc, op| match op {
                Operation::Backspace => acc / 10,
                Operation::Oct => format!("{:o}", acc).parse::<usize>().unwrap(),
                Operation::Map(from, to) => acc
                    .to_string()
                    .replace(&from, &to)
                    .parse::<usize>()
                    .unwrap(),
                Operation::Append(x) => acc * 10 + x,
                Operation::Multiply(mult) => acc * mult,
                Operation::Divide(div) => acc / div,
            })
        })
        .unique()
        .sum()
}

fn part2(input: &str) -> usize {
    input
        .lines()
        .map(|line| line.as_bytes().to_vec())
        .map(|line| match line {
            line if line.contains(&b'b') => Operation::Backspace,
            line if line.contains(&b'o') => Operation::Oct,
            line if line.contains(&b'*') => Operation::Multiply((line[1] - b'0') as usize),
            line if line.contains(&b'/') => Operation::Divide((line[1] - b'0') as usize),
            line if line.contains(&b'>') => {
                Operation::Map((line[0] - b'0').to_string(), (line[3] - b'0').to_string())
            }
            _ => Operation::Append((line[0] - b'0') as usize),
        })
        .collect_vec()
        .pipe(|v| (v, vec![0], HashSet::new()))
        .pipe(move |(ops, mut stack, mut seen)| {
            std::iter::from_fn(move || match stack.pop() {
                Some(curr) => match curr {
                    curr if curr <= 9999 && seen.insert(curr) => stack
                        .extend(ops.iter().map(|op| match op {
                            Operation::Backspace => curr / 10,
                            Operation::Oct => format!("{:o}", curr).parse::<usize>().unwrap(),
                            Operation::Map(from, to) => {
                                curr.to_string().replace(from, to).parse::<usize>().unwrap()
                            }
                            Operation::Append(x) => curr * 10 + x,
                            Operation::Multiply(mult) => curr * mult,
                            Operation::Divide(div) => curr / div,
                        }))
                        .pipe(|_| Some(curr)),

                    _ => Some(0), // so from_fn doesn't terminate early
                },
                None => None,
            })
        })
        .sum()
}

fn main() {
    aoc::run(DAY, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
9
*9
/2
1->9
oct
bksp
";

    #[test]
    fn part1_example() {
        // assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 69);
    }
}
