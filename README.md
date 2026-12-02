# Advent of Code 2026 — Rust

```sh
./new-day.sh 3                       # scaffold src/bin/day03.rs + inputs/day03.txt
cargo run --release --bin day03      # run both parts against your input, with timings
cargo test --bin day03               # run the example tests for that day
cargo test                           # run every day's tests
```

- Solutions: `src/bin/dayNN.rs` — implement `part1` / `part2` (each takes `&str`), paste the
  puzzle's example into `EXAMPLE` and its expected answers into the tests.
- Shared helpers: `src/lib.rs` (crate name `aoc`) — put reusable parsing/grid code here.
- Inputs: `inputs/dayNN.txt` (git-ignored). To auto-download, put your adventofcode.com
  `session` cookie in `AOC_SESSION` or a `.aoc-session` file (also git-ignored).
