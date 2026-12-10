use anyhow::bail;
use crate::{problem, ProblemPart};

pub struct Parameters {}

fn from_part(part: ProblemPart) -> Parameters {
    Parameters {}
}

fn solve(input: String, parameters: Parameters) -> anyhow::Result<usize> {
    bail!("Unimplemented!");
}

problem!(10);