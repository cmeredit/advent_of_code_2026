use advent_of_code_2026::run;
use std::process;

fn main() {
    if let Err(e) = run() {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
