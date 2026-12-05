use std::{collections::HashSet, iter::repeat_n};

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
        .map(|line| {
            if line.contains(&b'b') {
                Operation::Backspace
            } else if line.contains(&b'o') {
                Operation::Oct
            } else if line.contains(&b'*') {
                Operation::Multiply((line[1] - b'0') as usize)
            } else if line.contains(&b'/') {
                Operation::Divide((line[1] - b'0') as usize)
            } else if line.contains(&b'>') {
                Operation::Map((line[0] - b'0').to_string(), (line[3] - b'0').to_string())
            } else {
                Operation::Append((line[0] - b'0') as usize)
            }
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
        .map(|line| {
            if line.contains(&b'b') {
                Operation::Backspace
            } else if line.contains(&b'o') {
                Operation::Oct
            } else if line.contains(&b'*') {
                Operation::Multiply((line[1] - b'0') as usize)
            } else if line.contains(&b'/') {
                Operation::Divide((line[1] - b'0') as usize)
            } else if line.contains(&b'>') {
                Operation::Map((line[0] - b'0').to_string(), (line[3] - b'0').to_string())
            } else {
                Operation::Append((line[0] - b'0') as usize)
            }
        })
        .collect_vec()
        .pipe(move |ops| {
            fn gp(ops: &Vec<Operation>, curr: usize, seen: &mut HashSet<usize>) -> HashSet<usize> {
                if curr > 9999 || !seen.insert(curr) {
                    HashSet::new()
                } else {
                    ops.iter().for_each(|op| match op {
                        Operation::Backspace => {
                            gp(ops, curr / 10, seen);
                        }
                        Operation::Oct => {
                            gp(ops, format!("{:o}", curr).parse::<usize>().unwrap(), seen);
                        }

                        Operation::Map(from, to) => {
                            gp(
                                ops,
                                curr.to_string().replace(from, to).parse::<usize>().unwrap(),
                                seen,
                            );
                        }
                        Operation::Append(x) => {
                            gp(ops, curr * 10 + x, seen);
                        }
                        Operation::Multiply(mult) => {
                            gp(ops, curr * mult, seen);
                        }
                        Operation::Divide(div) => {
                            gp(ops, curr / div, seen);
                        }
                    });

                    seen.clone()
                }
            }
            gp(&ops, 0, &mut HashSet::new()).iter().sum()
        })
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
