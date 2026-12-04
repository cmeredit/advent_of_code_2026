use crate::errors::InvalidPartError;
use crate::io_util::get_input;
use anyhow::Context;
use std::cmp::Ordering;
use std::collections::HashMap;

type Count = (usize, usize);

// Sort in descending/ascending order for parts 1/2
const PART_1_ORDERING: fn(&Count, &Count) -> Ordering =
    |(_, c1): &Count, (_, c2): &Count| c2.cmp(c1);
const PART_2_ORDERING: fn(&Count, &Count) -> Ordering =
    |(_, c1): &Count, (_, c2): &Count| c1.cmp(c2);

#[allow(unused)]
pub fn run(part: u8) -> anyhow::Result<()> {
    // Grab the input as a string
    let input = get_input(1)?;

    match part {
        1 => solve(&input[..], PART_1_ORDERING),
        2 => solve(&input[..], PART_2_ORDERING),
        _ => Err(InvalidPartError).context(format!("Invalid part: {}", part)),
    }
    .map(|result| {
        // Consume the computed value here.
        println!("Result: {}", result);
    })
}

fn solve<F>(input: &str, ordering: F) -> anyhow::Result<usize>
where
    F: FnMut(&Count, &Count) -> Ordering,
{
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
    counts.sort_by(ordering);

    // Multiply the first 3 IDs
    let mut id_acc: usize = 1;
    for (id, count) in counts.iter().take(3) {
        id_acc *= id;
        println!("ID {}: Count {}", id, count);
    }

    Ok(id_acc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io_util::tests::get_examples;

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    // Day 1, part 1, example 1
    #[test]
    fn pt1_ex1() {
        assert_eq!(solve(INPUT, PART_1_ORDERING).unwrap(), 186276);
    }

    #[test]
    fn pt2_ex1() {
        assert_eq!(solve(INPUT, PART_2_ORDERING).unwrap(), 193050);
    }

    fn test_examples<F>(filename: &str, ordering: F)
    where
        F: FnMut(&Count, &Count) -> Ordering + Copy,
    {
        let examples = get_examples(filename);
        for (input, output) in examples {
            assert_eq!(solve(&input[..], ordering).unwrap(), output);
        }
    }

    #[test]
    fn pt1_examples() {
        test_examples("resources/day_1/part 1 examples.txt", PART_1_ORDERING);
    }
    #[test]
    fn pt2_examples() {
        test_examples("resources/day_1/part 2 examples.txt", PART_2_ORDERING);
    }
}
