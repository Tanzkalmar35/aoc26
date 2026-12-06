use crate::util::read_lines;

pub fn run() -> usize {
    let lines = read_lines("./src/day04/input.txt").unwrap();

    lines
        .map_while(Result::ok)
        .map(|line| process_barcode(&line))
        .sum()
}

pub fn process_barcode(code: &str) -> usize {
    let bytes = code.as_bytes();

    for p in 1..=bytes.len() {
        // slots[r] = the color fixed for residue class r, or '?' if none yet
        let mut slots = vec![b'?'; p];

        let ok = bytes.iter().enumerate().all(|(i, &c)| {
            if c == b'?' {
                return true;
            }
            let slot = &mut slots[i % p];
            if *slot == b'?' {
                *slot = c;
                true
            } else {
                *slot == c
            }
        });

        if ok {
            return p;
        }
    }

    0 // only reached for an empty line
}
