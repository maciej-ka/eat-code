use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let nums: Vec<i32> = input
        .split_ascii_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();

    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{}", nums.len()).unwrap();
}
