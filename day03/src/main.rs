const INPUT: &str = include_str!("input.txt");

fn main() {
    let grid: Vec<&[u8]> = INPUT.lines().map(str::as_bytes).collect();
    let size = grid.len();

    let mut cnt = 0;

    for len in 1..size {
        for x in 0..(size - len) {
            for y in 0..(size - len) {
                if grid[x][y] == b'#'
                    && grid[x + len][y] == b'#'
                    && grid[x][y + len] == b'#'
                    && grid[x + len][y + len] == b'#'
                {
                    cnt += 1;
                }
            }
        }
    }

    println!("part1: {cnt}");

    let mut cnt = 0;

    for len in 1..size {
        for x in 0..(size - len) {
            for y in 0..(size - len) {
                for tweak in 0..len {
                    if grid[x + tweak][y] == b'#'
                        && grid[x + len][y + tweak] == b'#'
                        && grid[x][y + len - tweak] == b'#'
                        && grid[x + len - tweak][y + len] == b'#'
                    {
                        cnt += 1;
                    }
                }

            }
        }
    }

    println!("part2: {cnt}");
}
