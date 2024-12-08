use std::ops::Range;
use std::str::FromStr;

const INPUT: &str = include_str!("input.txt");

fn is_safe(report: &[i64]) -> bool {
    let dists: Vec<i64> = report.iter().zip(&report[1..]).map(|(&a, &b)| b - a).collect();

    let find_bad = |range: Range<i64>| dists.iter().find(|&d| !range.contains(d));

    let asc = dists.iter().all(|d| (1..=3).contains(d));
    let desc = dists.iter().all(|d| (-3..=-1).contains(d));

    asc || desc
}

fn main() {
    let mut num_safe = 0;
    let mut num_maybe_safe = 0;

    for line in INPUT.lines() {
        let mut report: Vec<i64> = line.split_whitespace().map(i64::from_str).collect::<Result<_, _>>().unwrap();

        let safe = is_safe(&report);
        if safe {
            num_safe += 1;
            num_maybe_safe += 1;
        } else {
            for i in 0..report.len() {
                report.swap(0, i);
                if is_safe(&report[1..]) {
                    num_maybe_safe += 1;
                    break;
                }
            }
        }
    }

    println!("part1: {num_safe}");
    println!("part2: {num_maybe_safe}");
}
