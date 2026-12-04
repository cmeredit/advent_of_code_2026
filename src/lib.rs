use anyhow::Context;
use errors::InvalidDayError;

mod day_1;
mod day_2;
mod day_3;
mod day_4;
mod errors;
mod io_util;

pub fn run(config: Config) -> anyhow::Result<()> {
    match config.day {
        1 => day_1::run(config.part),
        2 => day_2::run(config.part),
        3 => day_3::run(config.part),
        4 => day_4::run(config.part),
        _ => Err(InvalidDayError).context(format!(
            "Received day {}, which has not been implemented.",
            config.day
        )),
    }
}

pub struct Config {
    pub day: u8,
    pub part: u8,
}

impl Config {
    fn get_arg_u8(mut args: impl Iterator<Item = String>) -> anyhow::Result<u8> {
        let arg = args.next().context("Missing argument")?;
        str::parse(&arg[..]).context(format!("Could not parse u8 from arg: {}", &arg[..]))
    }
    pub fn build(mut args: impl Iterator<Item = String>) -> anyhow::Result<Config> {
        // Skip first argument - usually contains program name
        args.next();

        let day = Self::get_arg_u8(&mut args)?;
        let part = Self::get_arg_u8(&mut args)?;

        Ok(Config { day, part })
    }
}
