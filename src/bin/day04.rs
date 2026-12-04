use itertools::Itertools;

use tap::Pipe;
const DAY: u8 = 4;

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .map(|line| {
            (1..=line.len())
                .filter(|sz| {
                    line.chunks(*sz)
                        .map(|chunk| {
                            chunk
                                .iter()
                                .enumerate()
                                .filter_map(|(i, c)| if *c != '?' { Some((i, *c)) } else { None })
                        })
                        .flatten()
                        .into_group_map()
                        .iter()
                        .all(|(_, v)| v.iter().unique().count() <= 1)
                })
                .next()
                .unwrap()
        })
        .sum()
}

fn part2(input: &str) -> usize {
    input
        .lines()
        .into_iter()
        .map(|c| c.chars())
        .flatten()
        .collect::<String>()
        .pipe_as_ref(part1)
}

fn main() {
    aoc::run(DAY, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    //     const EXAMPLE: &str = "\
    // ???
    //     ";
    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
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
