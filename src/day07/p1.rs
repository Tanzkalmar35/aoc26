use std::collections::HashMap;

use crate::util::read_lines;

#[derive(Debug, Clone)]
enum PosInfo {
    Coords(isize, isize),           // x, y
    InBetween(String, String),      // label, label
    OffsetOf(String, isize, isize), // base, offset_x, offset_y
}

pub fn run() -> usize {
    let lines = read_lines("./src/day07/input.txt").unwrap();
    let mut positions: HashMap<String, Vec<PosInfo>> = HashMap::new();

    for line in lines.map_while(Result::ok) {
        let parts = line.split(" ").collect::<Vec<&str>>();
        let label = parts[0].to_string();

        match format!("{} {}", parts[1], parts[2]).as_str() {
            "is at" => {
                // "A is at 10606,13707"
                let pos = parts[3].split(",").collect::<Vec<&str>>();
                let x_pos = pos[0].parse::<isize>().unwrap();
                let y_pos = pos[1].parse::<isize>().unwrap();

                positions
                    .entry(label)
                    .and_modify(|infos| infos.push(PosInfo::Coords(x_pos, y_pos)))
                    .or_insert(vec![PosInfo::Coords(x_pos, y_pos)]);
            }
            "is between" => {
                // "D is between E and B"
                let info = PosInfo::InBetween(parts[3].to_string(), parts[4].to_string());
                positions
                    .entry(label)
                    .and_modify(|infos| infos.push(info.clone()))
                    .or_insert(vec![info]);
            }
            _ => {
                // "G is +0,-0 from H"
                let pos = parts[2].split(",").collect::<Vec<&str>>();
                let x_offset = pos[0].parse::<isize>().unwrap();
                let y_offset = pos[1].parse::<isize>().unwrap();
                let info = PosInfo::OffsetOf(parts[4].to_string(), x_offset, y_offset);

                positions
                    .entry(label)
                    .and_modify(|infos| infos.push(info.clone()))
                    .or_insert(vec![info]);
            }
        }
    }

    0
}

fn backtrace_from(node: String, dict: HashMap<String, Vec<PosInfo>>) -> (isize, isize) {
    let shovel_entry = dict.get(&node).unwrap();
    let mut next_to_solve = shovel_entry;
    let mut solution: Option<(isize, isize)> = None;

    while solution.is_none() {
        match next_to_solve.po
    }

    (0, 0)
}
