use std::io::{self, Read};

const MAX: usize = 999;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut counts = [0; MAX + 1];
    for line in input.lines() {
        let id: usize = line.parse().unwrap();
        counts[id] += 1;
    }

    let mut top1 = Top::new(0, isize::MAX);
    let mut top2 = Top::new(0, isize::MAX);
    let mut top3 = Top::new(0, isize::MAX);

    for (id, &count) in counts.iter().enumerate() {
        if count == 0 { continue }
        if count < top1.count {
            top3 = top2;
            top2 = top1;
            top1 = Top::new(id, count);
        } else if count < top2.count {
            top3 = top2;
            top2 = Top::new(id, count);
        } else if count < top3.count {
            top3 = Top::new(id, count);
        }
    }

    println!("{:?}", top1.id * top2.id * top3.id);
}

#[derive(Default)]
struct Top {
    id: usize,
    count: isize,
}

impl Top {
    fn new(id: usize, count: isize) -> Self {
        Self {
            id,
            count
        }
    }
}

