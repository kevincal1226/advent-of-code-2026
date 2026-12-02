//! Shared helpers for Advent of Code 2026 solutions.
//!
//! Each day lives in `src/bin/dayNN.rs` and calls [`run`] from `main`.

use std::fmt::Display;
use std::time::Instant;

/// Reads the puzzle input for `day` from `inputs/dayNN.txt` (relative to the project root).
///
/// Windows line endings are normalized to `\n`; trailing whitespace is left alone.
pub fn input(day: u8) -> String {
    let path = format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!("couldn't read {path}: {e}\nRun `./new-day.sh {day}` or paste your input there.")
    });
    raw.replace("\r\n", "\n")
}

/// Loads the input for `day`, then runs and times both parts.
pub fn run<A: Display, B: Display>(
    day: u8,
    part1: impl FnOnce(&str) -> A,
    part2: impl FnOnce(&str) -> B,
) {
    let input = input(day);
    println!("Day {day:02}");
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

fn timed<T: Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("  {label}: {answer}  ({:.2?})", start.elapsed());
}
