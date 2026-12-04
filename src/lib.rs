use std::fmt::{Display, Formatter};
use anyhow::{Context, bail};
use errors::InvalidDayError;
use crate::io_util::get_input;

mod day_1;
mod day_2;
mod day_3;
mod day_4;
mod errors;
mod io_util;

pub fn run(config: Config) -> anyhow::Result<()> {
    match config.day {
        1 => day_1::Solution::run(config.part),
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

trait ProblemParameters {
    fn get_day() -> u8;
    fn get_input() -> anyhow::Result<String> {
        get_input(Self::get_day())
    }
    fn from_part(part: ProblemPart) -> Self;
}

trait ProblemSolution<T: ProblemParameters> {

    fn solve(input: String, parameters: T) -> anyhow::Result<usize>;
    fn solve_part(part: ProblemPart) -> anyhow::Result<usize> {
        Self::solve(T::get_input()?, T::from_part(part))
    }

    fn run(part: ProblemPart) -> anyhow::Result<()> {
        Self::solve_part(part).map(|result| {
            // Consume the computed value here.
            println!("Result: {}", result);
        })
    }
}

// Sets up the "natural" implementations of ProblemParameters, ProblemSolution, and tests
// This way, we can just program `solve` and `from_part`, and not use all that other boilerplate
#[macro_export]
macro_rules! problem {
    ($x:expr) => {

        use crate::ProblemParameters;
        use crate::ProblemSolution;

        impl ProblemParameters for Parameters {
            fn get_day() -> u8 {
                $x
            }

            fn from_part(part: ProblemPart) -> Self {
                from_part(part)
            }
        }
        
        pub struct Solution {}
        
        impl ProblemSolution<Parameters> for Solution {
            fn solve(input: String, parameters: Parameters) -> anyhow::Result<usize> {
                solve(input, parameters)
            }
        }

        #[cfg(test)]
        mod tests {
            use super::*;
            use crate::io_util::tests::test_examples;

            #[test]
            fn pt1_examples() {
                test_examples::<Parameters, Solution>(ProblemPart::One);
            }
            #[test]
            fn pt2_examples() {
                test_examples::<Parameters, Solution>(ProblemPart::Two);
            }
        }

    };
}
