use std::collections::HashMap;
use crate::{ProblemPart, create_problem_boilerplate};
use anyhow::bail;

pub struct Parameters {}

fn from_part(_part: ProblemPart) -> Parameters {
    Parameters {}
}

type Location = (isize, isize);
type Offset = (isize, isize);
#[derive(Debug, Clone)]
enum Instruction {
    Absolute(Location),
    Relative(Offset, String),
    Between(String, String),
}

fn parse_pair(input: &str) -> anyhow::Result<(isize, isize)> {
    let mut parts = input.split(",");

    let x: isize = parts
        .next()
        .context("Missing x coordinate")
        .and_then(|x| str::parse(x).context("x coordinate must be a number"))?;
    let y: isize = parts
        .next()
        .context("Missing y coordinate")
        .and_then(|y| str::parse(y).context("y coordinate must be a number"))?;

    Ok((x, y))
}

// input: unlabeled instruction string
fn parse_instruction(input: &str) -> anyhow::Result<Instruction> {
    let marker_char = *input.as_bytes().first().unwrap();
    match marker_char {
        b'a' => {
            // 'a't

            // Excise the "at " prefix
            let input = &input[3..];

            let (x, y) = parse_pair(input)?;

            Ok(Absolute((x, y)))
        }
        b'b' => {
            // 'b'etween

            // Excise the "between " prefix
            let input = &input[8..];

            let mut parts = input.split(" ");

            let first_label = parts
                .next()
                .expect("'Between' instruction needs first label");

            // skip the "and"
            parts.next();

            let second_label = parts
                .next()
                .expect("'Between' instruction needs second label");

            // Why are we converting to owned strings? I don't really know!
            // Probably don't need to at all.
            Ok(Between(first_label.to_string(), second_label.to_string()))
        }
        b'+' | b'-' => {
            let mut parts = input.split(" ");

            let offset = parts
                .next()
                .expect("'Relative' instruction needs coordinates");
            let offset = parse_pair(offset)?;

            // skip the "from"
            parts.next();

            let label = parts.next().expect("'Relative' instruction needs label");

            Ok(Relative(offset, label.to_string()))
        }
        _ => bail!("Invalid instruction marker character. Got: '{}'", input),
    }
}

struct LocationManager {
    instructions: HashMap<String, Instruction>,
    location_cache: HashMap<String, Location>,
}

impl LocationManager {

    // input: \n separated list of labeled instructions
    fn new(input: &str) -> LocationManager {
        todo!()
    }

    fn compute_location(&mut self, location: String) -> Location {
        todo!()
    }

}

fn solve(input: String, _parameters: Parameters) -> anyhow::Result<Location> {

    let mut location_manager = LocationManager::new(&input[..]);

    Ok(location_manager.compute_location("SHOVEL".parse().unwrap()))

}

type OutputType = Location;
create_problem_boilerplate!(7);

#[cfg(test)]
mod tests {
    use crate::io_util::tests::get_examples;
    use super::*;

    fn test_examples<P: ProblemParameters, S: ProblemSolution<P, Location>>(part: ProblemPart) {
        let filename = &format!("resources/day_{}/part {} examples.txt", P::get_day(), part);
        let examples = get_examples(filename, |x| {
            let mut parts = x.split(",");
            let x: isize = str::parse(parts.next().expect("There should be an x coordinate")).expect("x should be a number");
            let y: isize = str::parse(parts.next().expect("There should be a y coordinate")).expect("y should be a number");
            (x, y)
        });
        for (input, output) in examples {
            assert_eq!(S::solve(input, P::from_part(part.clone())).unwrap(), output);
        }
    }

    #[test]
    fn pt1_examples() {
        test_examples::<Parameters, Solution>(ProblemPart::One);
    }
    #[test]
    fn pt2_examples() {
        test_examples::<Parameters, Solution>(ProblemPart::Two);
    }
}
