use std::collections::HashMap;

const INPUT: &str = include_str!("input.txt");

fn main() {
    let mut freq = HashMap::new();

    for line in INPUT.lines() {
        let n = line.parse::<u32>()
            .expect("invalid input");
        *freq.entry(n).or_insert(0u32) += 1;
    }

    let mut entries = freq.iter().map(|(&n, &cnt)| (n, cnt)).collect::<Vec<_>>();

    entries.sort_by_key(|&(_, cnt)| cnt);

    let top = &entries[entries.len().saturating_sub(3)..];

    let product: u64 = top.iter().map(|&(n, _)| u64::from(n)).product();

    println!("part1: {product}");

    let bot = &entries[..3];

    let product: u64 = bot.iter().map(|&(n, _)| u64::from(n)).product();

    println!("part2: {product}");
}
