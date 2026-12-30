// https://codeforces.com/problemset/submission/71/404148068

use std::io::{self, Read};

fn shorten(str: &str) -> String {
    if str.len() <= 10 {
        return str.to_owned();
    }

    let mut chars = str.chars();
    let mut result = String::with_capacity(5);
    result.push(chars.next().unwrap());
    result.push_str(&format!("{}", str.len() - 2));
    result.push(chars.last().unwrap());
    result
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut lines = input.lines();
    let n: usize = lines.next().unwrap().parse().unwrap();

    for word in lines.take(n) {
        println!("{}", shorten(word));
    }
}
