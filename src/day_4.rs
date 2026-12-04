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

fn solve(input: &str) -> anyhow::Result<u32> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_examples(filename: &str) -> Vec<(String, u32)> {
        let examples = fs::read_to_string(filename).unwrap();

        examples
            .split(";\n")
            .map(|str| {
                let mut parts = str.split(":");
                let input = parts.next().expect(
                    &format!("Example input should be valid. Got example line: {}", str)[..],
                );
                let output: u32 = str::parse(parts.next().expect(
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
