use itertools::Itertools;

use crate::util::read_lines;

pub fn run() -> usize {
    let lines = read_lines("./src/day10/input.txt").unwrap();
    lines.chunk_by(key)
    0
}
