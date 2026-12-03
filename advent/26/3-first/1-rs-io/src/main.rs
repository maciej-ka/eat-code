use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut grid = Vec::<Vec<u8>>::with_capacity(20);
    for line in input.lines() {
        grid.push(line.bytes().collect());
    }

    let rows = grid.len();
    let cols = grid.first().unwrap().len();
    let mut res = 0;

    for y0 in 0..(rows - 1) {
        for x0 in 0..(cols - 1) {
            if grid[y0][x0] != b'#' { continue }

            let max_d = (rows - y0 - 1).min(cols - x0 - 1);
            for d in 1..=max_d {
                if grid[y0 + d][x0 + d] != b'#' { continue }
                if grid[y0 + d][x0] != b'#' { continue }
                if grid[y0][x0 + d] != b'#' { continue }
                res += 1;
            }
        }
    }

    println!("{res}");
}
