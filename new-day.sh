#!/usr/bin/env bash
# Scaffold a new day: ./new-day.sh <day>
#   - creates src/bin/dayNN.rs from a template (never overwrites)
#   - creates inputs/dayNN.txt, downloading it if a session cookie is available
#     (set AOC_SESSION, or put the cookie value in a .aoc-session file)
set -euo pipefail
cd "$(dirname "$0")"

YEAR=2026
day=$((10#${1:?usage: $0 <day>}))
dd=$(printf '%02d' "$day")
src="src/bin/day$dd.rs"
inp="inputs/day$dd.txt"

mkdir -p src/bin inputs

if [[ -e $src ]]; then
  echo "$src already exists, leaving it alone"
else
  sed "s/{{DAY}}/$day/" > "$src" <<'EOF'
const DAY: u8 = {{DAY}};

fn part1(input: &str) -> u64 {
    todo!()
}

fn part2(input: &str) -> u64 {
    todo!()
}

fn main() {
    aoc::run(DAY, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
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
EOF
  echo "created $src"
fi

if [[ -s $inp ]]; then
  echo "$inp already exists"
else
  session="${AOC_SESSION:-}"
  if [[ -z $session && -f .aoc-session ]]; then session=$(tr -d '[:space:]' < .aoc-session); fi

  if [[ -n $session ]]; then
    if curl -fsS -A "advent-of-code-rust-template" -b "session=$session" \
        "https://adventofcode.com/$YEAR/day/$day/input" -o "$inp"; then
      echo "downloaded $inp"
    else
      : > "$inp"
      echo "download failed (puzzle not unlocked yet, or session expired?) — created empty $inp"
    fi
  else
    : > "$inp"
    echo "created empty $inp — paste your input there (or set AOC_SESSION / .aoc-session to auto-download)"
  fi
fi
