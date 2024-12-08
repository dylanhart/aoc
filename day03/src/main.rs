use std::str::FromStr;
use regex::bytes::Regex;

const INPUT: &str = include_str!("input.txt");

const MUL: &str = r#"mul\((?<a>\d+),(?<b>\d+)\)"#;
const DO: &str = r#"do\(\)"#;
const DONT: &str = r#"don't\(\)"#;

fn count_muls(input: &[u8]) -> i64 {
    let search = Regex::new(MUL).unwrap();
    let mut sum: i64 = 0;

    for captures in search.captures_iter(input) {
        let a = captures.name("a").unwrap();
        let a = i64::from_str(std::str::from_utf8(a.as_bytes()).unwrap()).unwrap();
        let b = captures.name("b").unwrap();
        let b = i64::from_str(std::str::from_utf8(b.as_bytes()).unwrap()).unwrap();

        sum += a * b;
    }

    sum
}

fn main() {
    println!("part1: {}", count_muls(INPUT.as_bytes()));

    let do_search = Regex::new(DO).unwrap();
    let dont_search = Regex::new(DONT).unwrap();

    let sections: Vec<&[u8]> = dont_search.split(INPUT.as_bytes()).collect();
    let mut sum = count_muls(sections[0]);
    for &section in &sections[1..] {
        if let Some(m) = do_search.find(section) {
            sum += count_muls(&section[m.end()..]);
        }
    }
    println!("part2: {sum}");
}
