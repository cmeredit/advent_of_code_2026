use std::collections::HashMap;
use crate::{ProblemPart, create_problem_boilerplate};
use anyhow::bail;

pub struct Parameters {}

fn from_part(_part: ProblemPart) -> Parameters {
    Parameters {}
}


enum Instruction {
    Absolute(isize, isize),
    Relative(isize, isize, String),
    Between(String, String),
}

// input: unlabeled instruction string
fn parse_instruction(input: &str) -> Instruction {
    todo!()
}

type Location = (isize, isize);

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
