use crate::{ProblemPart, create_problem_boilerplate, set_up_example_tests};
use anyhow::Context;
use std::cmp::Ordering;
use std::collections::HashMap;

type Count = (usize, usize);
type OrderingFunction = fn(&Count, &Count) -> Ordering;
pub struct Parameters {
    ordering: Box<OrderingFunction>,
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

type OutputType = usize;
create_problem_boilerplate!(1);
set_up_example_tests!(1);
