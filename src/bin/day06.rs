use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use itertools::Itertools;
use phf::{Map, phf_map};
use tap::Pipe;

const DAY: u8 = 6;

const STARTING_POINTS: Map<usize, (usize, usize)> = phf_map! {
    1usize =>(47,30),
    2usize =>(29,59),
    3usize => (56,35)
};
// const STARTING_POINTS: Map<usize, (usize, usize)> = phf_map! {
//     1usize =>(11,20),
//     2usize =>(10,22),
//     3usize => (12,20)
// };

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
        .into_iter()
        // .map(move |(k, v)| (k, BTreeSet::<usize>::from_iter(v)))
        .collect::<HashMap<usize, Vec<usize>>>();

    let corners = adjlist
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .collect_vec();

    for (start_corner, deltas) in corners
        .into_iter()
        .cartesian_product([[(0, 1), (1, 0)], [(1, 0), (0, 1)]].into_iter())
    {
        let mut coordinates: HashMap<usize, (usize, usize)> = HashMap::new();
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
            });

        println!("{:?}", coordinates);
        // go one way, then go the other way
        // then iterate through the adjlist, updating ones who have exactly 2 "previous", take the
        // max of their x,y coordinates of their parents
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
        // assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
