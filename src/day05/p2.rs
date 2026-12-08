use std::collections::BTreeMap;

use itertools::Itertools;
use regex::Regex;

use crate::util::read_lines;

pub fn run() -> usize {
    let mut lines = read_lines("./src/day05/input.txt").unwrap();

    let line = lines.nth(0).unwrap().unwrap();
    let instrs = Vec::from_iter(line.split(" ").map(String::from));

    let mut res: BTreeMap<usize, Vec<&String>> = BTreeMap::new();

    // for perm in instrs.iter().permutations(instrs.len()).unique() {
    //     let r = parse_instrs(perm.iter().map(|instr| instr.as_str()).collect());
    //     res.insert(r, perm);
    // }

    let mut is_full = true;
    let mut i = 1;

    loop {
        for perm in instrs.iter().permutations(i) {
            println!("{:?}", perm);
            if let Ok(count) = parse_instrs(perm.iter().map(|instr| instr.as_str()).collect()) {
                res.insert(count, perm);
                is_full = false;
            } else {
                break;
            }
        }

        if is_full {
            break;
        } else {
            println!("{}", res.keys().sum::<usize>());
            i += 1;
        }
    }

    // for (k, v) in &res {
    //     println!("{k}: {:?}", v);
    // }

    res.keys().sum()
}

fn parse_instrs(line: Vec<&str>) -> Result<usize, ()> {
    let mut res = 0;
    let mut is_full = true;

    for instr in line {
        let re_num = Regex::new(r"\[[0-9]\]").unwrap();
        let re_mul = Regex::new(r"\[\*[0-9]\]").unwrap();
        let re_div = Regex::new(r"\[/[0-9]\]").unwrap();
        let re_ass = Regex::new(r"\[[0-9]->[0-9]\]").unwrap();
        let re_oct = Regex::new(r"\[oct\]").unwrap();
        let re_bksp = Regex::new(r"\[bksp\]").unwrap();

        if re_num.is_match(instr) {
            let mut delta = res.to_string();

            if delta.len() == 4 {
                continue;
            }

            let num = instr.split("").nth(2).unwrap();
            delta.push(num.chars().nth(0).unwrap());
            res = delta.parse::<usize>().unwrap();
            is_full = false;
        } else if re_mul.is_match(instr) {
            let num = instr.split("").nth(3).unwrap();
            let delta = num.parse::<usize>().unwrap();
            let prov_res = res * delta;
            if prov_res.to_string().len() > 4 {
                continue;
            } else {
                res = prov_res;
            }
            is_full = false;
        } else if re_div.is_match(instr) {
            let num = instr.split("").nth(3).unwrap();
            let delta = num.parse::<usize>().unwrap();
            res /= delta;
            // is_full = false;
        } else if re_ass.is_match(instr) {
            let res_str = res.to_string();
            let mut spl = instr.trim().split("");
            let a = spl.nth(2).unwrap();
            let b = spl.nth(2).unwrap();
            res = res_str.replace(a, b).parse::<usize>().unwrap();
            // is_full = false;
        } else if re_oct.is_match(instr) {
            let prov_res = format!("{:o}", res).parse::<usize>().unwrap();
            if prov_res.to_string().len() > 4 {
                continue;
            } else {
                res = prov_res;
            }
            is_full = false;
        } else if re_bksp.is_match(instr) {
            if res.to_string().len() == 1 {
                res = 0;
                continue;
            }
            let mut delta = res.to_string();
            delta.pop();
            res = delta.parse::<usize>().unwrap();
            // is_full = false;
        }
    }

    return if is_full {
        Err(())
    } else {
        Ok(res)
    }
}
