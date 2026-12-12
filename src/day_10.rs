use crate::{ProblemPart, problem};
use anyhow::bail;

pub struct Parameters {}

fn from_part(part: ProblemPart) -> Parameters {
    Parameters {}
}

fn solve(input: String, parameters: Parameters) -> anyhow::Result<usize> {
    bail!("Unimplemented!");
}

problem!(10);
type OutputType = usize;
