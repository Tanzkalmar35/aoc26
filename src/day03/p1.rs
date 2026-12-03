use std::{collections::HashMap, str::Lines};

use crate::{day03::matrix, util::read_lines};

pub fn run() -> usize {
    let lines = read_lines("./src/day03/input.txt").unwrap();
    let mut rows = 0;
    let mut cols = 0;
    let mut data: Vec<char> = vec![];

    for line in lines.map_while(Result::ok) {
        let chs = line.chars();

        if cols == 0 {
            cols = line.len();
        }

        rows += 1;
        data.append(&mut chs.collect());
    }

    let matrix = matrix::Matrix::new(rows, cols, data);
    find_squares(matrix)
}

fn find_squares(m: matrix::Matrix<char>) -> usize {
    let mut squares_found = 0;
    let mut lower_bounds_found: HashMap<usize, Vec<usize>> = HashMap::new();

    for i in 0..m.rows {
        lower_bounds_found.clear();
        for j in 0..m.cols {
            let cell = m.get(i, j).unwrap();
            if cell == &'#' {
                for k in i + 1..m.rows {
                    let l_cell = m.get(k, j).unwrap();
                    if l_cell == &'#' {
                        if let Some(cols) = lower_bounds_found.get(&k) {
                            for col in cols {
                                if j - *col == k - i {
                                    squares_found += 1;
                                }
                            }

                            lower_bounds_found
                                .entry(k)
                                .and_modify(|cols| cols.push(j))
                                .or_insert(vec![j]);
                        } else {
                            lower_bounds_found
                                .entry(k)
                                .and_modify(|cols| cols.push(j))
                                .or_insert(vec![j]);
                        }
                    }
                }
            }
        }
    }

    squares_found
}
