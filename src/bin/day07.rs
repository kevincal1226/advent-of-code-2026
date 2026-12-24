use core::panic;
use std::{
    collections::{HashMap, HashSet},
    todo,
};

use itertools::Itertools;
use regex::Regex;
use tap::Conv;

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
    let mut coordinates: HashMap<String, (i64, i64)> = HashMap::new();

    let location_re = Regex::new(r"([A-Z]+) is at (-?\d+),(-?\d+)").unwrap();
    let between_re = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    let delta_re = Regex::new(r"([A-Z]+) is \+?(-?\d+),\+?(-?\d+) from ([A-Z]+)").unwrap();

    let mut locations: HashSet<String> = HashSet::new();

    #[derive(Clone, Debug, PartialEq)]
    struct Row {
        coefficients: HashMap<String, f64>,
        rhs: (f64, f64),
    }

    let mut matrix = input
        .lines()
        .map(|line| {
            if let Some(caps) = location_re.captures(line) {
                locations.insert(caps[1].to_string());
                coordinates.insert(
                    caps[1].to_string(),
                    (
                        caps[2].parse::<i64>().unwrap(),
                        caps[3].parse::<i64>().unwrap(),
                    ),
                );
                Row {
                    coefficients: HashMap::from([(caps[1].to_string(), 1.0)]),
                    rhs: (
                        caps[2].parse::<f64>().unwrap(),
                        caps[3].parse::<f64>().unwrap(),
                    ),
                }
            } else if let Some(caps) = between_re.captures(line) {
                locations.insert(caps[1].to_string());
                locations.insert(caps[2].to_string());
                locations.insert(caps[3].to_string());
                Row {
                    coefficients: HashMap::from([
                        (caps[1].to_string(), 2.0),
                        (caps[2].to_string(), -1.0),
                        (caps[3].to_string(), -1.0),
                    ]),
                    rhs: (0.0, 0.0),
                }
            } else if let Some(caps) = delta_re.captures(line) {
                locations.insert(caps[1].to_string());
                locations.insert(caps[4].to_string());
                Row {
                    coefficients: HashMap::from([
                        (caps[1].to_string(), 1.0),
                        (caps[4].to_string(), -1.0),
                    ]),
                    rhs: (
                        caps[2].parse::<f64>().unwrap(),
                        caps[3].parse::<f64>().unwrap(),
                    ),
                }
            } else {
                panic!("Failed on {}", line)
            }
        })
        .collect::<Vec<Row>>();

    let mut row_i = 0;
    for col_name in locations.iter() {
        //find some guy that has the col name in its coefficients and is nonzero
        let index = matrix.iter().skip(row_i).find_position(|a| {
            a.coefficients.contains_key(col_name) && a.coefficients[col_name] != 0.0
        });

        if index == None {
            continue;
        }

        let index = index.unwrap().0;
        matrix.swap(row_i, index + row_i);

        let pivot_coeff = matrix[row_i].coefficients[col_name];

        // set col_name's coefficient to 1
        matrix[row_i].coefficients.iter_mut().for_each(|(_, v)| {
            *v /= pivot_coeff;
        });
        matrix[row_i].rhs.0 /= pivot_coeff;
        matrix[row_i].rhs.1 /= pivot_coeff;

        let pivot_row = matrix[row_i].clone();

        // update all other rows to have their col_name zero'd out
        matrix.iter_mut().for_each(|other_row| {
            if other_row.coefficients.contains_key(col_name) && *other_row != pivot_row {
                let mult_coeff = other_row.coefficients[col_name];

                for (name, coeff) in pivot_row.coefficients.iter() {
                    other_row
                        .coefficients
                        .entry(name.clone())
                        .and_modify(|a| *a -= *coeff * mult_coeff)
                        .or_insert(0.0 - *coeff * mult_coeff);
                }
                other_row.rhs.0 -= mult_coeff * pivot_row.rhs.0;
                other_row.rhs.1 -= mult_coeff * pivot_row.rhs.1;
            }
        });

        row_i += 1;
    }

    matrix.iter().for_each(|row| {
        if row.coefficients.contains_key("X")
            && row.coefficients.iter().all(|a| a.0 == "X" || *a.1 == 0.0)
        {
            println!("{:?}", row.rhs);
        }
    });

    69
}

fn main() {
    aoc::run(DAY, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 0,0
B is +2,+2 from C
A is between B and C
";

    #[test]
    fn part1_example() {
        // assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
