use crate::{ProblemParameters, ProblemPart};
use crate::ProblemSolution;
use anyhow::Context;
use std::cmp::Ordering;
use std::collections::HashMap;

type Count = (usize, usize);

pub struct Solution {}
pub struct Parameters {
    ordering: Box<fn(&Count, &Count) -> Ordering>,
}

fn from_part(part: ProblemPart) -> Parameters {
    // Sort in descending/ascending order for parts 1/2
    match part {
        ProblemPart::One => Parameters {
            ordering: Box::new(|(_, c1): &Count, (_, c2): &Count| c2.cmp(c1)),
        },
        ProblemPart::Two => Parameters {
            ordering: Box::new(|(_, c1): &Count, (_, c2): &Count| c1.cmp(c2)),
        },
    }
}

fn solve(input: String, parameters: Parameters) -> anyhow::Result<usize> {
    // Count the IDs
    let mut counts = HashMap::new();
    for id in input.split_whitespace() {
        let id: usize = str::parse(id).context(format!("Invalid ID string: {}", id))?;
        let count = counts.entry(id).or_insert(0);
        *count += 1;
    }

    // Get the key/value pairs in a vec so we can sort
    let mut counts: Vec<(usize, usize)> = counts.into_iter().collect();

    // Sort in prescribed order. Parts 1/2 require different sorting
    counts.sort_by(parameters.ordering);

    // Multiply the first 3 IDs
    let mut id_acc: usize = 1;
    for (id, count) in counts.iter().take(3) {
        id_acc *= id;
        println!("ID {}: Count {}", id, count);
    }

    Ok(id_acc)
}

impl ProblemParameters for Parameters {
    fn get_day() -> u8 {
        1
    }

    fn from_part(part: ProblemPart) -> Self {
        from_part(part)
    }
}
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
