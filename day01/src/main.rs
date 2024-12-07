use std::collections::{HashMap, HashSet};
use std::str::FromStr;

const INPUT: &str = include_str!("input.txt");

fn main() {
    let mut left = Vec::new();
    let mut right = Vec::new();

    for line in INPUT.lines() {
        let mut numbers = line.split_whitespace()
            .map(i64::from_str)
            .map(Result::unwrap);

        let a = numbers.next().unwrap();
        left.push(a);

        let b = numbers.next().unwrap();
        right.push(b);
    }

    left.sort();
    right.sort();

    let sum: i64 = left.iter().zip(&right).map(|(&a, &b)| i64::abs(a - b)).sum();

    println!("part1: {sum}");

    let to_check = HashSet::<i64>::from_iter(left.iter().copied());
    let mut freq = HashMap::new();
    for &n in &right {
        *freq.entry(n).or_insert(0) += 1;
    }

    let sum: i64 = to_check.iter().map(|&n| n * freq.get(&n).unwrap_or(&0)).sum();

    println!("part2: {sum}");
}
