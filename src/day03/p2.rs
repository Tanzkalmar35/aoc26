use crate::{day03::matrix, util::read_lines};

pub fn run() -> usize {
    let lines = read_lines("./src/day03/input.txt").unwrap();
    let mut rows = 0;
    let mut cols = 0;
    let mut data: Vec<char> = vec![];
    let mut res = 0;

    for line in lines.map_while(Result::ok) {
        let chs = line.chars();

        if cols == 0 {
            cols = line.len();
        }

        rows += 1;
        data.append(&mut chs.collect());
    }

    let matrix = matrix::Matrix::new(rows, cols, data);
    let mut points: Vec<(f32, f32)> = Vec::new();

    for i in 0..matrix.rows {
        for j in 0..matrix.cols {
            if *matrix.get(i, j).unwrap() == '#' {
                points.push((i as f32, j as f32));
            }
        }
    }

    for p1 in &points {
        for p2 in &points {
            if p1 == p2 {
                continue;
            }

            let vx = p2.0 - p1.0;
            let vy = p2.1 - p1.1;

            let r = (p1.0 - vy, p1.1 + vx);
            let s = (p2.0 - vy, p2.1 + vx);

            if points.contains(&r) && points.contains(&s) {
                res += 1;
            }
        }
    }

    res / 4
}
