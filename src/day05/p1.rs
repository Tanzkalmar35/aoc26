use std::collections::{BTreeMap, HashMap};

use regex::Regex;

use crate::util::read_lines;

pub fn run() -> usize {
    let mut lines = read_lines("./src/day05/input.txt").unwrap();

    let line = lines.nth(0).unwrap().unwrap();
    let instrs = Vec::from_iter(line.split(" ").map(String::from));

    let mut res: BTreeMap<usize, Vec<String>> = BTreeMap::new();

    for i in &instrs {
        for j in &instrs {
            for k in &instrs {
                let window = &[i.clone(), j.clone(), k.clone()];
                let r = parse_instrs(window);
                res.insert(r, window.to_vec());
            }

            let window = &[i.clone(), j.clone()];
            let r = parse_instrs(window);
            res.insert(r, window.to_vec());
        }

        let window = &[i.clone()];
        let r = parse_instrs(window);
        res.insert(r, window.to_vec());
    }

    for (k, v) in &res {
        println!("{k}: {:?}", v);
    }

    res.keys().sum()
}

fn parse_instrs(line: &[String]) -> usize {
    let mut res = 0;

    for instr in line {
        let re_num = Regex::new(r"\[[0-9]\]").unwrap();
        let re_mul = Regex::new(r"\[\*[0-9]\]").unwrap();
        let re_div = Regex::new(r"\[/[0-9]\]").unwrap();
        let re_ass = Regex::new(r"\[[0-9]->[0-9]\]").unwrap();
        let re_oct = Regex::new(r"\[oct\]").unwrap();
        let re_bksp = Regex::new(r"\[bksp\]").unwrap();

        if re_num.is_match(instr) {
            let num = instr.split("").nth(2).unwrap();
            let mut delta = res.to_string();
            delta.push(num.chars().nth(0).unwrap());
            res = delta.parse::<usize>().unwrap();
        } else if re_mul.is_match(instr) {
            let num = instr.split("").nth(3).unwrap();
            let delta = num.parse::<usize>().unwrap();
            res = res * delta;
        } else if re_div.is_match(instr) {
            let num = instr.split("").nth(3).unwrap();
            let delta = num.parse::<usize>().unwrap();
            res /= delta;
        } else if re_ass.is_match(instr) {
            let res_str = res.to_string();
            let mut spl = instr.trim().split("");
            let a = spl.nth(2).unwrap();
            let b = spl.nth(2).unwrap();
            res = res_str.replace(a, b).parse::<usize>().unwrap();
        } else if re_oct.is_match(instr) {
            res = format!("{:o}", res).parse::<usize>().unwrap();
        } else if re_bksp.is_match(instr) {
            if res.to_string().len() == 1 {
                res = 0;
                continue;
            }
            let mut delta = res.to_string();
            delta.pop();
            res = delta.parse::<usize>().unwrap();
        }
    }

    res
}
