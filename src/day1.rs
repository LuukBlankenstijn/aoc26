use std::collections::HashMap;

use aoc_runner_derive::{aoc, aoc_generator};

#[aoc_generator(day1)]
fn parse(input: &str) -> Vec<i64> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

#[aoc(day1, part1)]
fn part1(input: &[i64]) -> i64 {
    let mut counts = HashMap::new();
    for i in input {
        counts.insert(i, 1 + counts.get(i).unwrap_or(&0));
    }

    let mut value = 1;
    for _ in 0..3 {
        let key = counts
            .iter()
            .max_by_key(|(_, v)| *v)
            .map(|(k, _)| *k)
            .unwrap();
        counts.remove(key);
        value *= key;
    }

    value
}

#[aoc(day1, part2)]
fn part2(input: &[i64]) -> i64 {
    let mut counts = HashMap::new();
    for i in input {
        counts.insert(i, 1 + counts.get(i).unwrap_or(&0));
    }

    let mut value = 1;
    for _ in 0..3 {
        let key = counts
            .iter()
            .min_by_key(|(_, v)| *v)
            .map(|(k, _)| *k)
            .unwrap();
        counts.remove(key);
        value *= key;
    }

    value
}
