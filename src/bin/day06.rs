use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;
use phf::{Map, phf_map};
use tap::Pipe;

const DAY: u8 = 6;

const STARTING_POINTS: Map<i64, (i64, i64)> = phf_map! {
    1i64 =>(47i64,30i64),
    2 =>(29,59),
    3 => (56,35)
};

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|line| line.to_string())
        .map(move |line| {
            line.split("-")
                .map(|nodes| {
                    nodes
                        .split(",")
                        .map(|s| s.parse::<usize>().unwrap())
                        .collect_vec()
                })
                .array_combinations::<2>()
                .map(move |v| {
                    v[0].iter()
                        .cartesian_product(v[1].iter())
                        .map(|(v1, v2)| vec![(*v1, *v2), (*v2, *v1)])
                        .flatten()
                        .collect_vec()
                })
                .collect::<Vec<Vec<(usize, usize)>>>()
        })
        .flatten()
        .flatten()
        .unique()
        .into_group_map()
        .pipe(move |m| {
            (
                m.len().isqrt() as usize,
                m.iter()
                    .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
                    .collect_vec(),
                m,
            )
        })
        .pipe(move |(n, corners, adjlist)| {
            corners
                .iter()
                .map(|c| {
                    (
                        HashSet::<usize>::new(),
                        VecDeque::<(usize, usize)>::from([(*c, 0)]),
                        &adjlist,
                    )
                })
                .map(move |(mut seen, mut queue, adjlist)| {
                    std::iter::from_fn(move || {
                        if let Some((curr, dist)) = queue.pop_front() {
                            if !seen.insert(curr) || dist == n {
                                Some(None)
                            } else {
                                queue
                                    .extend(adjlist[&curr].iter().map(|next| (*next, dist + 1)))
                                    .pipe(|_| {
                                        if dist == n - 1 {
                                            Some(Some(curr))
                                        } else {
                                            Some(None)
                                        }
                                    })
                            }
                        } else {
                            None
                        }
                    })
                })
                .flatten()
                .collect::<Vec<Option<usize>>>()
        })
        .iter()
        .flatten()
        .counts()
        .into_iter()
        .filter_map(|(k, v)| if v == 4 { Some(*k) } else { None })
        .next()
        .unwrap()
}

fn part2(input: &str) -> usize {
    let adjlist = input
        .lines()
        .map(|line| line.to_string())
        .map(move |line| {
            line.split("-")
                .map(|nodes| {
                    nodes
                        .split(",")
                        .map(|s| s.parse::<i64>().unwrap())
                        .collect_vec()
                })
                .array_combinations::<2>()
                .map(move |v| {
                    v[0].iter()
                        .cartesian_product(v[1].iter())
                        .map(|(v1, v2)| vec![(*v1, *v2), (*v2, *v1)])
                        .flatten()
                        .collect_vec()
                })
                .collect::<Vec<Vec<(i64, i64)>>>()
        })
        .flatten()
        .flatten()
        .unique()
        .into_group_map()
        .into_iter()
        .collect::<HashMap<i64, Vec<i64>>>();

    let corners = adjlist
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .collect_vec();

    for (start_corner, deltas) in corners
        .into_iter()
        .cartesian_product([[(0, 1), (1, 0)], [(1, 0), (0, 1)]].into_iter())
    {
        let mut coordinates: HashMap<i64, (i64, i64)> = HashMap::new();
        coordinates.insert(start_corner, (0, 0));
        adjlist[&start_corner]
            .iter()
            .zip(deltas)
            .for_each(|(next, delta)| {
                let mut curr = *next;
                let mut curr_coords = delta;

                loop {
                    coordinates.insert(curr, curr_coords);
                    curr_coords.0 += delta.0;
                    curr_coords.1 += delta.1;

                    if adjlist[&curr].len() == 2 {
                        break;
                    } else {
                        curr = *adjlist[&curr]
                            .iter()
                            .filter(|a| adjlist[a].len() < 4 && !coordinates.contains_key(a))
                            .next()
                            .unwrap();
                    }
                }

                while let Some((vertex, neighbors)) = adjlist
                    .iter()
                    .filter(|(vertex, neighbors)| {
                        !coordinates.contains_key(vertex)
                            && neighbors
                                .iter()
                                .filter(|n| coordinates.contains_key(n))
                                .count()
                                == 2
                    })
                    .next()
                {
                    let known_coordinates = neighbors
                        .iter()
                        .filter_map(|n| {
                            if coordinates.contains_key(n) {
                                Some(coordinates[n])
                            } else {
                                None
                            }
                        })
                        .collect_vec();

                    let max_x = known_coordinates
                        .iter()
                        .max_by(|a, b| a.0.cmp(&b.0))
                        .unwrap()
                        .0;
                    let max_y = known_coordinates
                        .iter()
                        .max_by(|a, b| a.1.cmp(&b.1))
                        .unwrap()
                        .1;

                    coordinates.insert(*vertex, (max_x, max_y));
                }
            });

        if let Ok(offset) = STARTING_POINTS
            .entries()
            .map(|(point, location)| {
                (
                    location.0 - coordinates[point].0,
                    location.1 - coordinates[point].1,
                )
            })
            .all_equal_value()
        {
            println!(
                "{:?}",
                (
                    coordinates[&2026].0 + offset.0,
                    coordinates[&2026].1 + offset.1
                )
            );
        }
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
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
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
