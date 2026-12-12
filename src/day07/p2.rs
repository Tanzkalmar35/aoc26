use std::{collections::HashMap, vec};

use crate::util::read_lines;

#[derive(Debug, Clone)]
enum PosInfo {
    Coords(isize, isize),           // x, y
    InBetween(String, String),      // label, label
    OffsetOf(String, isize, isize), // base, offset_x, offset_y
}

pub fn run() -> (isize, isize) {
    let lines = read_lines("./src/day07/input.txt").unwrap();
    let mut positions: HashMap<String, Vec<PosInfo>> = HashMap::new();

    for line in lines.map_while(Result::ok) {
        let parts = line.split(" ").collect::<Vec<&str>>();
        let label = parts[0].to_string();

        if label == "X" {
            println!("Found x in input");
        }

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
                let info = PosInfo::InBetween(parts[3].to_string(), parts[5].to_string());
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

    backtrace_from(positions)
}

fn backtrace_from(dict: HashMap<String, Vec<PosInfo>>) -> (isize, isize) {
    let mut solved: HashMap<String, (isize, isize)> = HashMap::new();
    let mut remaining = dict.clone();

    for (label, pos_infos) in dict {
        for info in pos_infos {
            match info {
                PosInfo::Coords(x, y) => {
                    solved.insert(label.clone(), (x, y));
                    remaining.remove(&label);
                    break;
                }
                _ => continue,
            }
        }
    }

    while !remaining.is_empty() {
        for (label, pos_info) in remaining.clone() {
            for info in pos_info {
                match info {
                    PosInfo::OffsetOf(base, offset_x, offset_y) => {
                        if let Some((x, y)) = solved.get(&base) {
                            let comp_x = x + offset_x;
                            let comp_y = y + offset_y;
                            solved.insert(label.clone(), (comp_x, comp_y));
                            remaining.remove(&label);
                        }
                    }
                    PosInfo::InBetween(p1, p2) => {
                        if let Some((x1, y1)) = solved.get(&p1)
                            && let Some((x2, y2)) = solved.get(&p2)
                        {
                            let comp_x = x1 + ((x2 - x1) / 2);
                            let comp_y = y1 + ((y2 - y1) / 2);
                            solved.insert(label.clone(), (comp_x, comp_y));
                            remaining.remove(&label);
                        }
                    }
                    _ => {}
                }
            }
            if label == "X" && solved.contains_key("X") {
                return *solved.get("X").unwrap();
            }
        }
    }

    *solved.get("X").unwrap()
}
