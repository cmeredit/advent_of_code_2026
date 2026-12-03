use anyhow::Context;
use errors::InvalidDayError;

mod errors;
mod day_1;
mod day_2;

pub fn run(day: u8, part: u8) -> anyhow::Result<()> {
    match day {
        1 => day_1::run(part),
        2 => day_2::run(),
        _ => Err(InvalidDayError).context(format!(
            "Received day {}, which has not been implemented.",
            day
        )),
    }
}

