use std::{cmp::Ordering::{Greater, Less}, io::{self, Read}};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut bytes: Vec<u8> = input.bytes().collect();
    bytes.sort_unstable_by(|&a, &b| { if ord(a) > ord(b) { Greater } else { Less }});
    // println!("{:?}", bytes);

    let mut result = 0;
    let mut current = 0;

    for &b in &bytes {
        if b == b'\n' { break }
        let pos = pos(b);
        let mut add = (pos + 6 - current) % 6;
        if add == 0 { add = 6 };
        result += add;
        current = pos;
    }

    println!("{:?}", result);
}

fn pos(b: u8) -> isize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        b'\n' => 0,
        _ => 0,
    }
}

fn ord(b: u8) -> isize {
    match b {
        b'r' => 0,
        b'v' => 1,
        b'b' => 2,
        b'g' => 3,
        b'y' => 4,
        b'o' => 5,
        b'\n' => 6,
        _ => 0,
    }
}
