use core::panic;
use std::{
    collections::{HashMap, HashSet},
    todo,
};

use regex::Regex;

const DAY: u8 = 7;

#[derive(Clone, Debug)]
enum Desc {
    Location(String, i64, i64),
    Between(String, String, String),
    Delta(String, i64, i64, String),
}

fn part1(input: &str) -> u64 {
    let location_re = Regex::new(r"([A-Z]+) is at (-?\d+),(-?\d+)").unwrap();
    let between_re = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    let delta_re = Regex::new(r"([A-Z]+) is \+?(-?\d+),\+?(-?\d+) from ([A-Z]+)").unwrap();
    let descs = input
        .lines()
        .map(|line| {
            if let Some(caps) = location_re.captures(line) {
                Desc::Location(
                    caps[1].to_string(),
                    caps[2].parse::<i64>().unwrap(),
                    caps[3].parse::<i64>().unwrap(),
                )
            } else if let Some(caps) = between_re.captures(line) {
                Desc::Between(
                    caps[1].to_string(),
                    caps[2].to_string(),
                    caps[3].to_string(),
                )
            } else if let Some(caps) = delta_re.captures(line) {
                Desc::Delta(
                    caps[1].to_string(),
                    caps[2].parse::<i64>().unwrap(),
                    caps[3].parse::<i64>().unwrap(),
                    caps[4].to_string(),
                )
            } else {
                panic!("Failed on {}", line)
            }
        })
        .collect::<Vec<Desc>>();

    let mut coordinates: HashMap<String, (i64, i64)> = HashMap::new();

    let mut stack = descs
        .clone()
        .into_iter()
        .filter(|a| match a {
            Desc::Location(_, _, _) => true,
            _ => false,
        })
        .collect::<Vec<Desc>>();

    while let Some(top) = stack.pop() {
        match top {
            Desc::Location(a, r, c) => {
                coordinates.insert(a.clone(), (r, c));
            }

            Desc::Between(a, b, c) => {
                let b_coord = coordinates[&b];
                let c_coord = coordinates[&c];
                coordinates.insert(
                    a.clone(),
                    ((b_coord.0 + c_coord.0) / 2, (b_coord.1 + c_coord.1) / 2),
                );
            }

            Desc::Delta(a, d_r, d_c, b) => {
                let b_coord = coordinates[&b];
                coordinates.insert(a.clone(), (b_coord.0 + d_r, b_coord.1 + d_c));
            }
        };

        descs
            .iter()
            .filter(|desc| match desc {
                Desc::Location(_, _, _) => false,
                Desc::Between(a, x, y) => {
                    !coordinates.contains_key(a)
                        && coordinates.contains_key(x)
                        && coordinates.contains_key(y)
                }
                Desc::Delta(a, _, _, x) => {
                    !coordinates.contains_key(a) && coordinates.contains_key(x)
                }
            })
            .for_each(|desc| {
                stack.push(desc.clone());
            });
    }

    println!("{:?}", coordinates["SHOVEL"]);

    69
}

fn part2(input: &str) -> u64 {
    let location_re = Regex::new(r"([A-Z]+) is at (-?\d+),(-?\d+)").unwrap();
    let between_re = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    let delta_re = Regex::new(r"([A-Z]+) is \+?(-?\d+),\+?(-?\d+) from ([A-Z]+)").unwrap();
    let descs = input
        .lines()
        .map(|line| {
            if let Some(caps) = location_re.captures(line) {
                Desc::Location(
                    caps[1].to_string(),
                    caps[2].parse::<i64>().unwrap(),
                    caps[3].parse::<i64>().unwrap(),
                )
            } else if let Some(caps) = between_re.captures(line) {
                Desc::Between(
                    caps[1].to_string(),
                    caps[2].to_string(),
                    caps[3].to_string(),
                )
            } else if let Some(caps) = delta_re.captures(line) {
                Desc::Delta(
                    caps[1].to_string(),
                    caps[2].parse::<i64>().unwrap(),
                    caps[3].parse::<i64>().unwrap(),
                    caps[4].to_string(),
                )
            } else {
                panic!("Failed on {}", line)
            }
        })
        .collect::<Vec<Desc>>();

    let mut coordinates: HashMap<String, (i64, i64)> = HashMap::new();

    let mut stack = descs
        .clone()
        .into_iter()
        .filter(|a| match a {
            Desc::Location(_, _, _) => true,
            _ => false,
        })
        .collect::<Vec<Desc>>();

    while let Some(top) = stack.pop() {
        match top {
            Desc::Location(a, r, c) => {
                coordinates.insert(a.clone(), (r, c));
            }

            Desc::Between(a, b, c) => {
                let a_coord = coordinates.get(&a);
                let b_coord = coordinates.get(&b);
                let c_coord = coordinates.get(&c);

                match (a_coord, b_coord, c_coord) {
                    (None, Some(b_coord), Some(c_coord)) => {
                        coordinates.insert(
                            a.clone(),
                            ((b_coord.0 + c_coord.0) / 2, (b_coord.1 + c_coord.1) / 2),
                        );
                    }
                    (Some(a_coord), None, Some(c_coord)) => {
                        coordinates.insert(
                            b.clone(),
                            (a_coord.0 * 2 - c_coord.0, a_coord.1 * 2 - c_coord.1),
                        );
                    }
                    (Some(a_coord), Some(b_coord), None) => {
                        coordinates.insert(
                            c.clone(),
                            (a_coord.0 * 2 - b_coord.0, a_coord.1 * 2 - b_coord.1),
                        );
                    }
                    (Some(_), Some(_), Some(_)) => (),
                    _ => panic!(),
                }
            }

            Desc::Delta(a, d_r, d_c, b) => {
                let a_coord = coordinates.get(&a);
                let b_coord = coordinates.get(&b);
                match (a_coord, b_coord) {
                    (None, Some(b_coord)) => {
                        coordinates.insert(a.clone(), (b_coord.0 + d_r, b_coord.1 + d_c));
                    }
                    (Some(a_coord), None) => {
                        coordinates.insert(b.clone(), (a_coord.0 - d_r, a_coord.1 - d_c));
                    }
                    (Some(_), Some(_)) => (),
                    _ => panic!("{:?}, {:?}", a_coord, b_coord),
                }
            }
        };

        descs
            .iter()
            .filter(|desc| match desc {
                Desc::Location(_, _, _) => false,
                Desc::Between(a, x, y) => {
                    [
                        coordinates.contains_key(a),
                        coordinates.contains_key(x),
                        coordinates.contains_key(y),
                    ]
                    .into_iter()
                    .filter(|x| *x)
                    .count()
                        == 2
                }
                Desc::Delta(a, _, _, x) => {
                    coordinates.contains_key(a) ^ coordinates.contains_key(x)
                }
            })
            .for_each(|desc| {
                stack.push(desc.clone());
            });
    }

    println!("{:?}", coordinates);

    69
}

fn main() {
    aoc::run(DAY, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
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
