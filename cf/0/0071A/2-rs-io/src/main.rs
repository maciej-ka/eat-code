// https://codeforces.com/contest/71/submission/404152412

use std::error::Error;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn Error>> {
    let mut lines = io::stdin().lock().lines();
    let n: usize = lines.next().unwrap()?.parse()?;

    for word in lines.take(n) {
        let word = word.unwrap();
        if word.len() > 10 {
            let mut chars = word.chars();
            println!(
                "{}{}{}",
                chars.next().unwrap(),
                word.len() - 2,
                chars.last().unwrap()
            );
        } else {
            println!("{}", word);
        }
    }

    Ok(())
}
