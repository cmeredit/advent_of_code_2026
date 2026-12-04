use anyhow::Context;
use std::fs;

pub fn get_input(day: u8) -> anyhow::Result<String> {
    let path = format!("resources/day_{}/input.txt", day);
    let error_message = format!("Failed to open input.txt for day {}", day);
    // Grab the input as a string
    fs::read_to_string(path).context(error_message)
}
