use std::{collections::HashMap, io::{self, Read}};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut solver = Solver{
        locs: HashMap::new(),
        rules: vec![],
    };

    for line in input.lines() {
        solver.parse(line);
    }

    while !solver.rules.is_empty() {
        let mut rules = std::mem::take(&mut solver.rules);
        rules.retain(|rule| !solver.process(rule));
        solver.rules = rules;

        if let Some((x, y)) = solver.locs.get("SHOVEL") {
            println!("{x},{y}");
            return;
        }
    }

}

struct Solver<'a> {
    locs: HashMap<&'a str, (isize, isize)>,
    rules: Vec<Rule<'a>>,
}

impl<'a> Solver<'a> {
    fn parse(&mut self, input: &'a str) {
        let words: Vec<&str> = input.split_whitespace().collect();
        let what = words[0];

        if words[2] == "at" {
            self.locs.insert(what, parse_coords(words[3]));
        } else if words[2] == "between" {
            self.rules.push(Rule::Between(words[0], words[3], words[5]));
        } else {
            let (x, y) = parse_coords(words[2]);
            self.rules.push(Rule::From(words[0], x, y, words[4]));
        }
    }

    // returns true if rule was processed
    fn process(&mut self, rule: &Rule<'a>) -> bool {
        match rule {
            Rule::From(a, dx, dy, b) => self.process_from(a, dx, dy, b),
            Rule::Between(a, b, c) => self.process_between(a, b, c),
        }
    }

    fn process_from(&mut self, a: &'a str, dx: &isize, dy: &isize, b: &'a str) -> bool {
        let a_loc = self.locs.get(a);
        let b_loc = self.locs.get(b);
        if a_loc.is_none() && b_loc.is_none() { return false }

        if let Some((x, y)) = b_loc {
            self.locs.insert(a, (x + dx, y + dy));
        } else if let Some((x, y)) = a_loc {
            self.locs.insert(b, (x - dx, y - dy));
        }
        true
    }

    fn process_between(&mut self, a: &'a str, b: &'a str, c: &'a str) -> bool {
        let a_loc = self.locs.get(a);
        let b_loc = self.locs.get(b);
        let c_loc = self.locs.get(c);

        if let None = a_loc && let Some((xb, yb)) = b_loc && let Some((xc, yc)) = c_loc {
            self.locs.insert(a, ((xb + xc) / 2, (yb + yc) / 2));
            return true;
        } else if let Some((xa, ya)) = a_loc && let None = b_loc && let Some((xc, yc)) = c_loc {
            self.locs.insert(b, ((xa + xa - xc), (ya + ya - yc)));
            return true;
        } else if let Some((xa, ya)) = a_loc && let Some((xb, yb)) = b_loc && let None = c_loc {
            self.locs.insert(c, ((xa + xa - xb), (ya + ya - yb)));
            return true;
        }
        false
    }
}

fn parse_coords(input: &str) -> (isize, isize) {
    let (a, b) = input.split_once(",").unwrap();
    (a.parse().unwrap(), b.parse().unwrap())
}

#[derive(Debug)]
enum Rule<'a> {
    Between(&'a str, &'a str, &'a str),
    From(&'a str, isize, isize, &'a str),
}

