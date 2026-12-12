use crate::{ProblemPart, create_problem_boilerplate};
use anyhow::bail;

pub struct Parameters {}

fn from_part(part: ProblemPart) -> Parameters {
    Parameters {}
}

fn solve(input: String, parameters: Parameters) -> anyhow::Result<usize> {
    bail!("Unimplemented!");
}

type OutputType = usize;
create_problem_boilerplate!(11);
