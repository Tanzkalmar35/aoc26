use std::collections::HashSet;

use crate::util::read_lines;

enum Button {
    Append(String),
    Mul(usize),
    Div(usize),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse(s: &str) -> Button {
    let s = s.trim_start_matches('[').trim_end_matches(']');
    if s == "oct" {
        Button::Oct
    } else if s == "bksp" {
        Button::Bksp
    } else if let Some(n) = s.strip_prefix('*') {
        Button::Mul(n.parse().unwrap())
    } else if let Some(n) = s.strip_prefix('/') {
        Button::Div(n.parse().unwrap())
    } else if let Some((a, b)) = s.split_once("->") {
        Button::Replace(a.to_string(), b.to_string())
    } else {
        Button::Append(s.to_string())
    }
}

fn apply(v: usize, button: &Button) -> usize {
    let new = match button {
        Button::Append(a) => format!("{v}{a}").parse().unwrap(),
        Button::Mul(a) => v * a,
        Button::Div(a) => v / a,
        Button::Replace(a, b) => v.to_string().replace(a.as_str(), b).parse().unwrap(),
        Button::Oct => format!("{v:o}").parse().unwrap(),
        Button::Bksp => v / 10,
    };
    // too wide for the screen: the button does nothing
    if new > 9999 { v } else { new }
}

pub fn run() -> usize {
    let mut lines = read_lines("./src/day05/input.txt").unwrap();
    let line = lines.next().unwrap().unwrap();
    let buttons: Vec<Button> = line.split_whitespace().map(parse).collect();

    let mut seen = HashSet::from([0]);
    let mut todo = vec![0];

    while let Some(v) = todo.pop() {
        for button in &buttons {
            let new = apply(v, button);
            if seen.insert(new) {
                todo.push(new);
            }
        }
    }

    seen.iter().sum()
}
