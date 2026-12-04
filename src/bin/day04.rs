use tap::Pipe;
const DAY: u8 = 4;

fn part1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .map(|line| {
            (1..=line.len())
                .filter_map(|sz| {
                    let chunks = line.chunks(sz).collect::<Vec<&[char]>>();

                    let mut pattern = vec!['?'; sz];
                    chunks.iter().for_each(|chunk| {
                        chunk.iter().enumerate().for_each(|(i, c)| {
                            if pattern[i] == '?' {
                                pattern[i] = *c;
                            }
                        })
                    });

                    if chunks.iter().all(|chunk| {
                        chunk
                            .iter()
                            .zip(pattern.iter())
                            .all(|(chunk_c, pattern_c)| match (chunk_c, pattern_c) {
                                (_, '?') => true,
                                ('?', _) => true,
                                (_, _) => chunk_c.eq(pattern_c),
                            })
                    }) {
                        Some(sz)
                    } else {
                        None
                    }
                })
                .next()
                .unwrap()
        })
        .sum()
}

fn part2(input: &str) -> usize {
    input
        .trim()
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
