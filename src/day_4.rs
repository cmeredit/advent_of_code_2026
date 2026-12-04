use crate::errors::InvalidPartError;
use anyhow::Context;
use std::fs;

#[allow(unused)]
pub fn run(part: u8) -> anyhow::Result<()> {
    // Grab the input as a string
    let input = fs::read_to_string("resources/day_4/input.txt")
        .context("Failed to open input.txt for current day")?;

    match part {
        1 => solve(&input[..]),
        2 => solve(&input[..]),
        _ => Err(InvalidPartError).context(format!("Invalid part: {}", part)),
    }
    .map(|result| {
        // Consume the computed value here.
        println!("Result: {}", result);
    })
}

// Checks whether "input" can be represented with an instructions pattern of length `pattern_length`
//
// For example, check_for_pattern("?vr", 2) should produce true (pattern "rv").
// For example, check_for_pattern("rgb", 2) should produce false ("r" != "b").
// For any string str of length n, check_for_pattern(str, n) should produce true.
fn check_for_pattern(_input: &str, pattern_length: usize) -> bool {
    // To check this, we need to confirm that all "grid aligned" slices of length `pattern_length`
    // are compatible with each other. I.e., no two slices can both assert a differing character
    // in the same position.
    //
    // For example, suppose `pattern_length` == 3 and `input` = "r???g???b". I'm thinking of this as
    // r?? ?g? ??b
    // or even more suggestively:
    //
    // r??
    // ?g?
    // ??b
    //
    // Think of amalgamating these entrywise: you'd get rgb!
    // But for something like "r??g?????" you'd get:
    //
    // r??
    // g??
    // ???
    //
    // This is an issue! The first column has two disagreeing entries!
    //
    // We could think about this "by rows", by taking slices like:
    // `&input[pattern_length*n..pattern_length*(n+1)]`
    // and then iterating over those slices. However, I think it's nicer to do things "by columns".
    // This would mean there's at most 1 non-"?" character in
    // {`input.as_bytes().get(n*pattern_length+column) | n in 0..?}
    // For any choice of column.
    for _column in 0..pattern_length {
        todo!()
    }
    todo!()
}

// A barcode is "completely unspecified" if it is entirely unknown.
fn is_completely_unspecified(input: &str) -> bool {
    input.as_bytes().iter().all(|byte_ref| *byte_ref == b'?')
}
fn get_pattern_length(input: &str) -> usize {
    // If the input consists entirely of "?" characters, we don't *need* to check anything else.
    // Honestly, I probably shouldn't even write this check, and just let the rest handle it.
    // It's a trivial performance gain and begs the question as to why the rest doesn't handle it.
    //
    // It could, but it just bugs me to leave such a simple "see if there's anything at all" hanging.
    // In production code, I wouldn't do something silly like this. I'll probably remove it before release.
    if is_completely_unspecified(input) {
        return 1usize;
    }

    for pattern_length in 1..=input.len() {
        if check_for_pattern(input, pattern_length) {
            return pattern_length;
        }
    }

    panic!("A string of length n has pattern length n, or possibly less.")
}

fn solve(input: &str) -> anyhow::Result<usize> {
    let inputs = input.split("\n");

    let result: usize = inputs.map(get_pattern_length).sum();

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_examples(filename: &str) -> Vec<(String, usize)> {
        let examples = fs::read_to_string(filename).unwrap();

        examples
            .split(";\n")
            .map(|str| {
                let mut parts = str.split(":");
                let input = parts.next().expect(
                    &format!("Example input should be valid. Got example line: {}", str)[..],
                );
                let output: usize = str::parse(parts.next().expect(
                    &format!("Example output should be valid. Got example line: {}", str)[..],
                ))
                .expect("Example output should be a number");
                (input.to_string(), output)
            })
            .collect()
    }

    fn test_examples(filename: &str) {
        let examples = get_examples(filename);
        for (input, output) in examples {
            assert_eq!(solve(&input[..]).unwrap(), output);
        }
    }

    #[test]
    fn pt1_examples() {
        test_examples("resources/day_4/part 1 examples.txt");
    }
}
