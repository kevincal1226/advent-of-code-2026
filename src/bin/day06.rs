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
        .map(move |(k, v)| (k, BTreeSet::<usize>::from_iter(v)))
        .collect::<HashMap<usize, BTreeSet<usize>>>();

    let corners = adjlist
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .collect_vec();

    let mut coords: HashMap<usize, (usize, usize)> = HashMap::new();

    for (start_corner, (first_delta, second_delta)) in corners
        .into_iter()
        .cartesian_product([((0, 1), (1, 0)), ((1, 0), (0, 1))].into_iter())
    {
        let mut curr_adjlist = adjlist.clone();
        // we'll add some artificial connections to all corner edges with their coordinates tracked,
        // and then gradually build the list of coordinates from there, then verifying the
        // coordinates of 1, 2, and 3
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
