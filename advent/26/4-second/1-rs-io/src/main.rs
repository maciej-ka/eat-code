use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let bytes: Vec<u8> = input.lines().flat_map(str::bytes).collect();
    for len in 1..=bytes.len() {
        if is_correct(len, &bytes) {
            println!("{:?}", len);
            return;
        }
    }
}

fn is_correct(length: usize, bytes: &[u8]) -> bool {
    for i in 0..length {
        let mut byte = bytes[i];
        let mut k = i + length;
        while k < bytes.len() {
            let next = bytes[k];
            k += length;

            if byte == next { continue }
            if next == b'?' { continue }

            if byte == b'?' {
                byte = next;
            } else {
                return false;
            }
        }
    }
    true
}
