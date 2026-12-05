use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let ops: Vec<Operation> = input
        .split_whitespace()
        .map(|x| parse(&x[1..x.len()-1]))
        .collect();

    let mut sum = 0;
    let mut visited = [0; 10000];
    let mut list = vec![0];

    while !list.is_empty() {
        let mut next: Vec<usize> = vec![];
        for &value in &list {
            for op in &ops {
                let res = op.apply_to(value);
                if visited[res] == 1 { continue }
                visited[res] = 1;
                sum += res;
                next.push(res);
            }
        }
        list = next;
    }

    println!("{:?}", sum);
}

fn parse(str: &str) -> Operation<'_> {
    let bytes: Vec<u8> = str.bytes().collect();
    if str.len() == 1 {
        Operation::Append(str.parse().unwrap())
    } else if str == "bksp" {
        Operation::Backspace()
    } else if bytes[0] == b'*' {
        Operation::Multiply(str[1..].parse().unwrap())
    } else if bytes[0] == b'/' {
        Operation::Divide(str[1..].parse().unwrap())
    } else if str == "oct" {
        Operation::Octal()
    } else if str.contains("->") {
        let vec: Vec<&str> = str.split("->").collect();
        Operation::Replace(vec[0], vec[1])
    } else {
        Operation::Append(0)
    }
}

enum Operation<'a> {
    Append(usize),
    Backspace(),
    Multiply(usize),
    Divide(usize),
    Octal(),
    Replace(&'a str, &'a str),
}

trait Applicable {
    fn apply_to(&self, num: usize) -> usize;
}

impl Applicable for Operation<'_> {
    fn apply_to(&self, num: usize) -> usize {
        let res = match self {
            Self::Append(x) => num * 10 + x,
            Self::Backspace() => num / 10,
            Self::Multiply(x) => num * x,
            Self::Divide(x) => num / x,
            Self::Octal() => format!("{:o}", num).parse().unwrap(),
            Self::Replace(from, to) => num.to_string().replace(from, to).parse().unwrap()
        };

        if res > 9999 {
            num
        } else {
            res
        }
    }
}

#[test]
fn test_append() {
    let append = parse("3");
    assert_eq!(append.apply_to(2), 23);
    assert_eq!(append.apply_to(0), 3);
    assert_eq!(append.apply_to(1234), 1234);
}

#[test]
fn test_multiply() {
    let multiply = parse("*3");
    assert_eq!(multiply.apply_to(2), 6);
    assert_eq!(multiply.apply_to(0), 0);
    assert_eq!(multiply.apply_to(4000), 4000);
}

#[test]
fn test_divide() {
    let multiply = parse("/7");
    assert_eq!(multiply.apply_to(118), 16);
    assert_eq!(multiply.apply_to(16), 2);
    assert_eq!(multiply.apply_to(0), 0);
}

#[test]
fn test_octal() {
    let multiply = parse("oct");
    assert_eq!(multiply.apply_to(123), 173);
    assert_eq!(multiply.apply_to(173), 255);
    assert_eq!(multiply.apply_to(8888), 8888);
}

#[test]
fn test_backspace() {
    let multiply = parse("bksp");
    assert_eq!(multiply.apply_to(26), 2);
    assert_eq!(multiply.apply_to(2), 0);
    assert_eq!(multiply.apply_to(0), 0);
}

#[test]
fn test_replace() {
    let multiply = parse("1->8");
    assert_eq!(multiply.apply_to(101), 808);
    assert_eq!(multiply.apply_to(0), 0);
}
