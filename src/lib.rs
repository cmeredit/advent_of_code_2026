use anyhow::Context;
use std::error::Error;
use std::fmt::{Display, Formatter};

mod day_1;
mod day_2;

pub fn run(day: u8) -> anyhow::Result<()> {
    match day {
        1 => day_1::run(),
        2 => day_2::run(),
        _ => Err(InvalidDayError).context(format!(
            "Received day {}, which has not been implemented.",
            day
        )),
    }
}

#[derive(Debug, Clone)]
struct InvalidDayError;

impl Display for InvalidDayError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid day")
    }
}

impl Error for InvalidDayError {}
