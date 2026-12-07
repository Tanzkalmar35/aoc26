use std::{
    io::{Write, stdout},
    sync::mpsc,
    thread,
    time::Instant,
};

use crossterm::{
    cursor, execute,
    terminal::{self, ClearType},
};

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod util;

const PREFIXES: [&str; 10] = [
    "Day 01-1: ",
    "Day 01-2: ",
    "Day 02-1: ",
    "Day 02-2: ",
    "Day 03-1: ",
    "Day 03-2: ",
    "Day 04-1: ",
    "Day 04-2: ",
    "Day 05-1: ",
    "Day 05-2: ",
];

fn main() {
    // println!("Day 01-1: {}", day01::p1::run());
    // println!("Day 01-2: {}", day01::p2::run());
    // println!("Day 02-1: {}", day02::p1::run());
    // println!("Day 02-2: {}", day02::p2::run());
    // println!("Day 03-1: {}", day03::p1::run());
    // println!("Day 03-2: {}", day03::p2::run());
    // println!("Day 04-1: {}", day04::p1::run());
    // println!("Day 04-2: {}", day04::p2::run());
    println!("Day 05-1: {}", day05::p1::run());
    // println!("Day 05-2: {}", day05::p2::run());

    // let (tx, rx) = mpsc::channel();
    // let mut handles = Vec::new();
    //
    // let mut out = stdout();
    //
    // // Enable raw mode
    // terminal::enable_raw_mode()?;
    //
    // // Capture starting position
    // let (_, start_row) = cursor::position()?;
    //
    // // Print prefixes at known positions
    // for (i, prefix) in PREFIXES.iter().enumerate() {
    //     execute!(
    //         out,
    //         cursor::MoveTo(0, start_row + i as u16),
    //         terminal::Clear(ClearType::CurrentLine),
    //     )?;
    //
    //     write!(out, "{prefix}")?;
    // }
    //
    // out.flush()?;
    //
    // // Spawn tasks
    // macro_rules! spawn_task {
    //     ($index:expr, $task:expr) => {{
    //         let tx = tx.clone();
    //
    //         handles.push(thread::spawn(move || {
    //             let start = Instant::now();
    //             let res = $task;
    //             let time = start.elapsed();
    //
    //             tx.send(($index, res, time)).unwrap();
    //         }));
    //     }};
    // }
    //
    // spawn_task!(0, day01::p1::run());
    // spawn_task!(1, day01::p2::run());
    // spawn_task!(2, day02::p1::run());
    // spawn_task!(3, day02::p2::run());
    // spawn_task!(4, day03::p1::run());
    // spawn_task!(5, day03::p2::run());
    // spawn_task!(6, day04::p1::run());
    // spawn_task!(7, day04::p2::run());
    // spawn_task!(8, day05::p1::run());
    // spawn_task!(9, day05::p2::run());
    //
    // drop(tx);
    //
    // // Receive results in completion order
    // for (i, res, time) in rx {
    //     execute!(
    //         out,
    //         cursor::MoveTo(PREFIXES[i].len() as u16, start_row + i as u16),
    //     )?;
    //
    //     write!(out, "{} ({:?})", res, time)?;
    //     out.flush()?;
    // }
    //
    // // Wait for threads
    // for handle in handles {
    //     handle.join().unwrap();
    // }
    //
    // // Restore terminal
    // terminal::disable_raw_mode()?;
    // execute!(out, cursor::MoveTo(0, start_row + PREFIXES.len() as u16))?;
    //
    // Ok(())
}
