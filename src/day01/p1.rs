use std::collections::{BTreeMap, HashMap};

use crate::day01::util::read_lines;

pub fn run() -> usize {
    let lines = read_lines("./src/day01/input.txt").unwrap();
    let mut counted: HashMap<usize, usize> = HashMap::new();

    for line in lines.map_while(Result::ok) {
        let processed = process(line);
        counted
            .entry(processed)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut a: Vec<(&usize, &usize)> = counted.iter().map(|(k, v)| (k, v)).collect();
    a.sort_by(|(k1, v1), (k2, v2)| v1.cmp(v2));

    let (first, _) = a.get(a.len() - 1).unwrap();
    let (second, _) = a.get(a.len() - 2).unwrap();
    let (third, _) = a.get(a.len() - 3).unwrap();

    // println!("{:?}", a.get(a.len() - 1).unwrap());
    // println!("{:?}", a.get(a.len() - 2).unwrap());
    // println!("{:?}", a.get(a.len() - 3).unwrap());

    *first * *second * *third
}

fn process(line: String) -> usize {
    line.trim()
        .parse::<usize>()
        .expect("Invalid line - not a number")
}
