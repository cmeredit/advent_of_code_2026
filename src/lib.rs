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
        //1 => day_1::Solution::run(config.part),
        // 2 => day_2::run(config.part),
        // 3 => day_3::run(config.part),
        // 4 => day_4::run(config.part),
        _ => Err(InvalidDayError).context(format!(
            "Received day {}, which has not been implemented.",
            config.day
        )),
    }
}

pub struct Config {
    pub day: u8,
    pub part: ProblemPart,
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
        let part = ProblemPart::from(Self::get_arg_u8(&mut args)?)?;

        Ok(Config { day, part })
    }
}

#[derive(Clone)]
pub enum ProblemPart {
    One,
    Two,
}

impl Display for ProblemPart {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ProblemPart::One => {write!(f, "1")}
            ProblemPart::Two => {write!(f, "2")}
        }
    }
}

impl ProblemPart {
    fn from(part: u8) -> anyhow::Result<ProblemPart> {
        match part {
            1 => Ok(ProblemPart::One),
            2 => Ok(ProblemPart::Two),
            _ => bail!("Problem part must be 1 or 2")
        }
    }
}