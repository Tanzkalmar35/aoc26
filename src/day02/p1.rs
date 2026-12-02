use crate::util::read_lines;

pub fn run() -> usize {
    let lines = read_lines("./src/day02/input.txt").unwrap();

    lines.map_while(Result::ok).map(|line| process(line)).sum()
}

fn process(line: String) -> usize {
    let mut result = 0;
    let mut chs = line.chars();

    let mut last_char: char = 'r';
    while let Some(ch) = chs.next() {
        result += dist(&last_char, &ch) as usize;
        last_char = ch;
    }

    result
}

fn dist(start: &char, end: &char) -> i8 {
    // Order: r-o-y-g-b-v
    let dists = vec!['r', 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v'];

    let mut start_idx: i8 = -1;
    let mut end_idx: i8 = -1;

    if start == end {
        return 6
    }

    for (idx, d) in dists.iter().enumerate() {
        if d == start {
            if start_idx == -1 {
                start_idx = idx as i8;
            }
        } else if d == end {
            if (idx as i8) < start_idx {
                continue;
            }
            if start_idx != -1 && end_idx == -1 {
                end_idx = idx as i8;
            }
        }

        if start_idx != -1 && end_idx != -1 {
            break;
        }
    }

    end_idx - start_idx
}
