use crate::errors::InvalidPartError;
use anyhow::Context;
use std::fs;

#[allow(unused)]
pub fn run(part: u8) -> anyhow::Result<()> {
    // Grab the input as a string
    let input = fs::read_to_string("resources/day_2/input.txt")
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

fn solve(_input: &str) -> anyhow::Result<u32> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_examples(filename: &str) -> Vec<String> {
        let examples = fs::read_to_string(filename).unwrap();

        examples.split(";").map(|str| {str.to_string()}).collect()
    }

    #[test]
    fn pt1_ex_one_square() {
        let examples = get_examples("resources/day_3/test_one_square.txt");
        for example in examples {
            assert_eq!(solve(&example[..]).unwrap(), 1);
        }
    }

    #[test]
    fn pt1_ex_two_squares() {
        let examples = get_examples("resources/day_3/test_two_squares.txt");
        for example in examples {
            assert_eq!(solve(&example[..]).unwrap(), 2);
        }
    }



    #[test]
    fn pt1_ex3() {
        let example = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(solve(&example[..]).unwrap(), 5);
    }

    #[test]
    fn pt1_ex4() {
        let example = "#####
#####
#####
#####
#####";
        assert_eq!(solve(&example[..]).unwrap(), 30);
    }
}