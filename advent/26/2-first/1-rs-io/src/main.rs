use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut result = 0;
    let mut current = 0;

    for b in input.bytes() {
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
        _ => 5,
    }
}
