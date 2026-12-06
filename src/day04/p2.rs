use std::fs;

pub fn run() -> usize {
    let line = fs::read_to_string("./src/day04/input.txt")
        .unwrap()
        .replace("\n", "")
        .replace(" ", "");

    process_barcode(&line)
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
