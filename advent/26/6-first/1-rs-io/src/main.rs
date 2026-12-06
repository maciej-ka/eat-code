use std::{collections::HashMap, io::{self, Read}};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut conn: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut imax = 0;

    for line in input.lines() {
        let (v, list) = line.split_once("-").unwrap();
        let v: usize = v.parse().unwrap();

        for u in list.split(",") {
            let u: usize = u.parse().unwrap();
            conn.entry(v).and_modify(|vec| vec.push(u)).or_insert(vec![u]);
            conn.entry(u).and_modify(|vec| vec.push(v)).or_insert(vec![v]);
            imax = imax.max(u).max(v);
        }
    }

    let mut visited = vec![0; imax + 1];
    let mut vec: Vec<usize> = vec![];

    for (&v, us) in &conn {
        if us.len() == 2 {
            vec.push(v);
            visited[v] = 1;
        }
    }

    while vec.len() > 1 {
       let mut next: Vec<usize> = vec![];
       for v in vec {
            for &u in conn.get(&v).unwrap() {
                if visited[u] == 0 {
                    visited[u] = 1;
                    next.push(u);
                }
            }
        }
        vec = next;
    }

    println!("{:?}", vec[0]);
}
