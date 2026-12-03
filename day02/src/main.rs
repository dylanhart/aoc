const INPUT: &str = include_str!("input.txt");

const CYCLE_LEN: usize = 6;

const fn offset(wp: char) -> usize {
    match wp {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid"),
    }
}

const fn distance(pos: usize, off: usize) -> usize {
    let mut dist = ((off + CYCLE_LEN) - (pos % CYCLE_LEN)) % CYCLE_LEN;
    if dist == 0 {
        dist = CYCLE_LEN;
    }
    dist
}

fn main() {
    let mut freq = [0; CYCLE_LEN];
    let mut pos = 0;
    for wp in INPUT.trim().chars() {
        let off = offset(wp);
        freq[off] += 1;
        pos += distance(pos, off);
    }

    println!("part1: {pos}");


    let mut pos = 0;
    for i in 0..CYCLE_LEN {
        let color = (CYCLE_LEN - i) % CYCLE_LEN;

        if freq[color] == 0 {
            continue;
        }

        pos += distance(pos, color);
        pos += CYCLE_LEN * (freq[color] - 1);
    }

    println!("part2: {pos}");
}
