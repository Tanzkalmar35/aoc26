use crate::util::read_lines;

struct Config {
    seed: String,
    pw_start: usize,
    pw_len: usize,
}

pub fn run() -> String {
    let cfg = parse_input("./src/day08/input.txt");

    let seed = cfg.seed.as_bytes();
    let first = cfg.pw_start + 100_000_000_000_000 - 1;
    (first..first + cfg.pw_len)
        .map(|mut p| {
            while p >= seed.len() {
                let d = p - seed.len();
                let m = ((8 * d + 1).isqrt() - 1) / 2;
                let k = d - m * (m + 1) / 2;
                p = 2 * m - k;
            }
            seed[p] as char
        })
        .collect()
}

fn parse_input(file_path: &str) -> Config {
    let lines = read_lines(file_path).unwrap();

    let mut seed: String = String::new();
    let mut pw_start: usize = 0;
    let mut pw_len: usize = 0;

    for line in lines.map_while(Result::ok) {
        let split = line.split(":").collect::<Vec<&str>>();
        match split[0] {
            "Seed" => seed = split[1].trim().to_string(),
            "Password start" => {
                pw_start = split[1].trim().parse::<usize>().unwrap();
            }
            "Password length" => pw_len = split[1].trim().parse::<usize>().unwrap(),
            _ => panic!("Invalid entry"),
        }
    }

    Config {
        seed,
        pw_start,
        pw_len,
    }
}
