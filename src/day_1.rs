use crate::errors::InvalidPartError;
use anyhow::Context;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs;

type Count = (u32, i32);

// Sort in descending/ascending order for parts 1/2
const PART_1_ORDERING: fn(&Count, &Count) -> Ordering =
    |(_, c1): &Count, (_, c2): &Count| c2.cmp(c1);
const PART_2_ORDERING: fn(&Count, &Count) -> Ordering =
    |(_, c1): &Count, (_, c2): &Count| c1.cmp(c2);

#[allow(unused)]
pub fn run() -> anyhow::Result<()> {
    // Grab the input as a string
    let input = fs::read_to_string("resources/day_1/input.txt")
        .context("Failed to open input.txt for current day")?;

    // Sort in descending/ascending order for parts 1/2
    let part_1_ordering = |(_, c1): &Count, (_, c2): &Count| c2.cmp(c1);
    let part_2_ordering = |(_, c1): &Count, (_, c2): &Count| c1.cmp(c2);

    // Consume the result here
    solve(&input[..], part_2_ordering).map(|result| {
        println!("Result: {}", result);
    })
}

fn solve<F>(input: &str, ordering: F) -> anyhow::Result<u32>
where
    F: FnMut(&Count, &Count) -> Ordering,
{
    // Count the IDs
    let mut counts = HashMap::new();
    for id in input.split_whitespace() {
        let id: u32 = str::parse(id).context(format!("Invalid ID string: {}", id))?;
        let count = counts.entry(id).or_insert(0);
        *count += 1;
    }

    // Get the key/value pairs in a vec so we can sort
    let mut counts: Vec<(u32, i32)> = counts.into_iter().collect();

    // Sort in prescribed order. Parts 1/2 require different sorting
    counts.sort_by(ordering);

    // Multiply the first 3 IDs
    let mut id_acc: u32 = 1;
    for (id, count) in counts.iter().take(3) {
        id_acc *= id;
        println!("ID {}: Count {}", id, count);
    }

    Ok(id_acc)
}

#[cfg(test)]
mod tests {
    use super::*;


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
    fn day1_pt1_ex1() {
        assert_eq!(solve(INPUT, PART_1_ORDERING).unwrap(), 186276);
    }

    #[test]
    fn day1_pt2_ex1() {
        assert_eq!(solve(INPUT, PART_2_ORDERING).unwrap(), 193050);
    }
}
