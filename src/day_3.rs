use crate::errors::InvalidPartError;
use anyhow::Context;
use std::cmp::min;
use std::fs;

#[allow(unused)]
pub fn run(part: u8) -> anyhow::Result<()> {
    // Grab the input as a string
    let input = fs::read_to_string("resources/day_3/input.txt")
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

fn get_byte_index(row: usize, col: usize, num_cols: usize) -> usize {
    // Each row ends in a '\n'. Don't forget to account for this when computing index!
    row * (num_cols + 1) + col
}

fn get_byte(input: &str, row: usize, col: usize, num_cols: usize) -> anyhow::Result<u8> {
    input
        .as_bytes()
        .get(get_byte_index(row, col, num_cols))
        .copied()
        .context(format!("Could not get byte at ({}, {})", row, col))
}

fn is_tree(input: &str, row: usize, col: usize, num_cols: usize) -> anyhow::Result<bool> {
    Ok(get_byte(input, row, col, num_cols)? == b'#')
}

// 4 coordinates form a square if...
// they are of the form (r1, c1), (r1, c2), (r2, c1), (r2, c1),
// and |r2 - r1| == |c2 - c1|.
//
// Some of this can be freely chosen, but some cannot.
//
// Start with tree with coordinate (r1, c1)
// Every square is of the form (r1, c1), (r1+o, c1), (r1, c1+o), (r1+o, c1+o) for some offset o.
//
// We therefore need to check all possible offsets.
//
// We could do this with iterators, and it would probably be much easier to read.
// However, I feel like solving it with manual indexing. Rather than repeatedly creating owned
// strings, we just make a mini cursor
//
// We could also probably do this by interpreting each row as a bitvector.
// Taking the bitwise-and of two rows indicates possible rectangles
fn solve(input: &str) -> anyhow::Result<u32> {
    let num_rows = input.bytes().filter(|b| *b == b'\n').count() + 1;
    let num_cols = input.split_whitespace().next().unwrap().len();

    let mut square_counter = 0;
    // Last row or column cannot be the top-left corner of a tree square
    for i in 0..(num_rows - 1) {
        for j in 0..(num_cols - 1) {
            // There is a tree at the current position!
            // Check for squares with this tree as the top-left corner.
            if is_tree(input, i, j, num_cols)? {
                let max_offset = min(num_rows - i, num_cols - j);

                for o in 1..max_offset {
                    // println!("Checking ({}, {})-({}, {})", i, j, i+o, j+o);
                    if is_tree(input, i, j + o, num_cols)?
                        && is_tree(input, i + o, j, num_cols)?
                        && is_tree(input, i + o, j + o, num_cols)?
                    {
                        // println!("({}, {})-({}, {}) is a tree-square!", i, j, i+o, j+o);
                        square_counter += 1;
                    }
                }
            }
        }
    }

    Ok(square_counter)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_examples(filename: &str) -> Vec<String> {
        let examples = fs::read_to_string(filename).unwrap();

        examples.split(";\n").map(|str| str.to_string()).collect()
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