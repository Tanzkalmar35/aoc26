use crate::util::read_lines;

pub fn run() -> usize {
    let lines = read_lines("./src/day02/input.txt").unwrap();

    lines.map_while(Result::ok).map(|line| process(line)).sum()
}

fn process(line: String) -> usize {
    let chs = line.chars();

    let mut reds: Vec<char> = vec![];
    let mut oranges: Vec<char> = vec![];
    let mut yellows: Vec<char> = vec![];
    let mut greens: Vec<char> = vec![];
    let mut blues: Vec<char> = vec![];
    let mut violets: Vec<char> = vec![];
    for ch in chs.clone() {
        match ch {
            'r' => reds.push(ch),
            'o' => oranges.push(ch),
            'y' => yellows.push(ch),
            'g' => greens.push(ch),
            'b' => blues.push(ch),
            'v' => violets.push(ch),
            _ => panic!("Unsupported!"),
        }
    }

    let mut ordered: Vec<char> = vec![];
    let mut blacklist: Vec<char> = vec!['r'];

    ordered.append(&mut reds);
    loop {
        if blacklist.len() == 6 {
            // All items blacklisted -> done
            break;
        }

        let next = furthest_except(blacklist.last().unwrap(), blacklist.clone());

        match next {
            'r' => panic!("Pre-inserted - should not happen"),
            'o' => ordered.append(&mut oranges),
            'y' => ordered.append(&mut yellows),
            'g' => ordered.append(&mut greens),
            'b' => ordered.append(&mut blues),
            'v' => ordered.append(&mut violets),
            _ => panic!("Unsupported!"),
        }

        blacklist.push(next);
    }

    calc(ordered)
}

fn furthest_except(c: &char, blacklist: Vec<char>) -> char {
    let indexed = vec!['r', 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v'];
    let mut visited: Vec<char> = vec![];
    let mut start: i8 = -1;

    for (idx, item) in indexed.iter().enumerate() {
        if item != c {
            start = idx as i8;
        }

        if blacklist.contains(item) || start == -1 {
            continue;
        }

        if !visited.contains(item) {
            visited.push(*item);
        }
    }

    *visited.last().unwrap()
}

// -------------------------- Reused from part 1

fn calc(line: Vec<char>) -> usize {
    let mut result = 0;

    let mut last_char: char = 'r';
    for ch in line {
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
