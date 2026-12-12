use crate::io_util::get_input;
use anyhow::{Context, bail};
use std::fmt::{Debug, Display, Formatter};

mod day_1;
mod day_10;
mod day_11;
mod day_12;
mod day_2;
mod day_3;
mod day_4;
mod day_5;
mod day_6;
mod day_7;
mod day_8;
mod day_9;
mod io_util;

const DAYS: &[fn(ProblemPart) -> anyhow::Result<()>] = &[
    day_1::Solution::run,
    day_2::Solution::run,
    day_3::Solution::run,
    day_4::Solution::run,
    day_5::Solution::run,
    day_6::Solution::run,
    day_7::Solution::run,
    day_8::Solution::run,
    day_9::Solution::run,
    day_10::Solution::run,
    day_11::Solution::run,
    day_12::Solution::run,
];

pub fn run(config: Config) -> anyhow::Result<()> {
    DAYS.get(config.day - 1).context(format!(
        "Received day {}, which has not been implemented.",
        config.day
    ))?(config.part)
}

pub struct Config {
    pub day: usize,
    pub part: ProblemPart,
}

impl Config {
    fn get_arg_usize(mut args: impl Iterator<Item = String>) -> anyhow::Result<usize> {
        let arg = args.next().context("Missing argument")?;
        str::parse(&arg[..]).context(format!("Could not parse u8 from arg: {}", &arg[..]))
    }
    pub fn build(mut args: impl Iterator<Item = String>) -> anyhow::Result<Config> {
        // Skip first argument - usually contains program name
        args.next();

        let day = Self::get_arg_usize(&mut args)?;
        let part = ProblemPart::from(Self::get_arg_usize(&mut args)?)?;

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
            ProblemPart::One => {
                write!(f, "1")
            }
            ProblemPart::Two => {
                write!(f, "2")
            }
        }
    }
}

impl ProblemPart {
    fn from(part: usize) -> anyhow::Result<ProblemPart> {
        match part {
            1 => Ok(ProblemPart::One),
            2 => Ok(ProblemPart::Two),
            _ => bail!("Problem part must be 1 or 2"),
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

trait ProblemSolution<T: ProblemParameters, U: Debug> {
    fn solve(input: String, parameters: T) -> anyhow::Result<U>;
    fn solve_part(part: ProblemPart) -> anyhow::Result<U> {
        Self::solve(T::get_input()?, T::from_part(part))
    }

    fn run(part: ProblemPart) -> anyhow::Result<()> {
        Self::solve_part(part).map(|result| {
            // Consume the computed value here.
            println!("Result: {:?}", result);
        })
    }
}

// Sets up the "natural" implementations of ProblemParameters, ProblemSolution, and tests
// This way, we can just program `solve` and `from_part`, and not use all that other boilerplate
#[macro_export]
macro_rules! create_problem_boilerplate {
    ($x:expr) => {
        use $crate::ProblemParameters;
        use $crate::ProblemSolution;

        impl ProblemParameters for Parameters {
            fn get_day() -> u8 {
                $x
            }

            fn from_part(part: ProblemPart) -> Self {
                from_part(part)
            }
        }

        pub struct Solution {}

        impl ProblemSolution<Parameters, OutputType> for Solution {
            fn solve(input: String, parameters: Parameters) -> anyhow::Result<OutputType> {
                solve(input, parameters)
            }
        }
    };
}

#[macro_export]
macro_rules! set_up_example_tests {
    ($x:expr) => {
        #[cfg(test)]
        mod tests {
            use super::*;
            use $crate::io_util::tests::test_examples;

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
