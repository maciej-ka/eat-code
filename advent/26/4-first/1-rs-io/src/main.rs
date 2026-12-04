use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut res = 0;
    for line in input.lines() {
        for len in 1..=line.len() {
            let bytes: Vec<u8> = line.bytes().collect();
            if is_correct(len, &bytes) {
                res += len;
                break;
            }
        }
    }
    println!("{:?}", res);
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
