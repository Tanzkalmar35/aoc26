use crate::util::read_lines;

struct Config {
    seed: String,
    pw_start: usize,
    pw_len: usize,
}

pub fn run() -> String {
    let cfg = parse_input("./src/day08/input.txt");

    let mut i = 1;
    let mut extended_pw: Vec<char> = cfg.seed.chars().collect::<Vec<char>>();

    loop {
        if extended_pw.len() >= cfg.pw_start + cfg.pw_len {
            break;
        }

        let extension = &mut extended_pw.clone()[(i - 1)..(i * 2) - 1];
        extension.reverse();

        extended_pw.append(&mut extension.to_vec());

        i += 1;
    }

    extended_pw[cfg.pw_start - 1..cfg.pw_start + cfg.pw_len - 1]
        .iter()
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
            "Password start" => pw_start = split[1].trim().parse::<usize>().unwrap(),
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
