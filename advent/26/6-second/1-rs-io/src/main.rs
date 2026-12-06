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

    let mut corners: Vec<usize> = vec![];

    for (&v, us) in &conn {
        if us.len() == 2 {
            corners.push(v);
        }
    }

    let ids = [1, 2, 3, 2026];
    // distance from corners [id][corner]
    let mut dist = [[0;4];4];

    for (i, &id) in ids.iter().enumerate() {
        for (k, &corner) in corners.iter().enumerate() {
            dist[i][k] = calc_distance(id, corner, &conn, imax);
        }
    }

    // predefined difference betwen 1 and 2
    let exp_diff = [
        // top left
        (47 + 30) - (29 + 59),
        // top right
        (47 - 30) - (29 - 59),
        // bottom left
        (-47 - 30) - (-29 - 59),
        // bottom right
        (-47 + 30) - (-29 + 59),
    ];

    let mut icorners = [0; 4];

    for i in 0..4 {
        let diff = dist[0][i] - dist[1][i];
        let k = exp_diff.iter().position(|x| *x == diff).unwrap();
        icorners[k] = i;
    }

    let edge = (conn.iter().len() as f64).sqrt() as isize;
    let x2026 = (dist[3][icorners[0]] - dist[3][icorners[1]] + edge) / 2;
    let y2026 = dist[3][icorners[0]] - x2026;
    let x1 = (dist[0][icorners[0]] - dist[0][icorners[1]] + edge) / 2;
    let y1 = dist[0][icorners[0]] - x1;

    println!("{:?},{:?}", 47 - y1 + y2026, 30 - x1 + x2026)
}

fn calc_distance(id: usize, corner: usize, conn: &HashMap<usize, Vec<usize>>, imax: usize) -> isize {
    let mut d = 1;
    let mut visited = vec![0; imax + 1];
    let mut list = vec![corner];
    visited[corner] = 1;

    loop {
        let mut next: Vec<usize> = vec![];
        for &v in &list {
            for &u in conn.get(&v).unwrap() {
                if u == id {
                    return d;
                }
                if visited[u] == 0 {
                    visited[u] = 1;
                    next.push(u);
                }
            }
        }
        list = next;
        d += 1;
    }
}
