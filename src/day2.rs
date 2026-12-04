use aoc_runner_derive::{aoc, aoc_generator};

const SEQUENCE: &str = "roygbv";

#[aoc_generator(day2)]
fn parse(input: &str) -> Vec<u32> {
    input
        .trim()
        .chars()
        .map(|c| SEQUENCE.find(c).unwrap() as u32)
        .collect()
}

#[aoc(day2, part1)]
fn part1(input: &[u32]) -> u32 {
    let mut current = 0;
    let mut sum = 0;
    for &next in input {
        sum += next - current;
        if next <= current {
            sum += 6;
        }
        current = next;
    }

    sum
}

#[aoc(day2, part2)]
fn part2(input: &[u32]) -> u32 {
    (6 * input.len() - 5) as u32
}
