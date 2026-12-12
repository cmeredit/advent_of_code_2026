use crate::{ProblemPart, create_problem_boilerplate};
use anyhow::bail;

pub struct Parameters {}

fn from_part(_part: ProblemPart) -> Parameters {
    Parameters {}
}

fn solve(_input: String, _parameters: Parameters) -> anyhow::Result<usize> {
    bail!("Unimplemented!");
}

type OutputType = usize;
create_problem_boilerplate!(12);
