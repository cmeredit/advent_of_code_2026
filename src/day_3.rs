use crate::{ProblemPart, create_problem_boilerplate, set_up_example_tests};
use anyhow::Context;
use std::cmp::min;

pub struct Parameters {
    count_rotated_squares: bool,
}

fn from_part(part: ProblemPart) -> Parameters {
    // Sort in descending/ascending order for parts 1/2
    match part {
        ProblemPart::One => Parameters {
            count_rotated_squares: false,
        },
        ProblemPart::Two => Parameters {
            count_rotated_squares: true,
        },
    }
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
// Start with tree with coordinate (r, c)
// Every (grid-aligned) square is of the form (r, c), (r+o, c), (r, c+o), (r+o, c+o) for some offset o.
// (r  , c)--(r  , c+o)
// |                  |
// (r+o, c)__(r+o, c+o)
//
// We therefore need to check all possible offsets.
//
// We could do this with iterators, and it would probably be much easier to read.
// However, I feel like solving it with manual indexing. Rather than repeatedly creating owned
// strings, we just make a mini cursor
//
// We could also probably do this by interpreting each row as a bitvector.
// Taking the bitwise-and of two rows indicates possible rectangles
//
//
//
//
// Part 2!
// Okay, looks like the offset approach was a good idea.
// With the bitvector approach, we'd have to do some weird stuff with offsets/shifting!
// That could still be elegant, but this is fine too.
//
// Anyway, start with tree with coordinate (r, c)
// Every (possibly rotated) square is of the form
// (r, c), (r+s, c+t), (r+t, c-s), (r+s+t, c-s+t).
//
//            (r, c)
//              /\
//             /  \
//            /    \
//           /      \
// (r+t, c-s)        \
//          \         (r+s, c+t)
//           \       /
//            \     /
//             \   /
//              \ /
//         (r+s+t, c-s+t)
//
// This is guaranteed to be a square. All sides have length sqrt(t^2 + s^2)
// Rotated squares have s, t > 0. For grid-aligned squares, take s=0, t>0.
// We can modify our original algorithm by always counting grid-aligned squares, but
// allow for rotated squares as well.
fn solve(input: String, parameters: Parameters) -> anyhow::Result<usize> {
    let input = &input[..];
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

                if parameters.count_rotated_squares {
                    // Rotated squares:
                    // Check all quads of the form
                    // (i, j), (i+s, j+t), (i+t, j-s), (i+s+t, j-s+t)
                    // with s, t > 0.
                    // The bounds of these two depend on each other, so choose in sequence

                    // Let's choose s. Our only restriction is that the corners are within the grid.
                    //
                    // (A) i+s < num_rows => s < num_rows - i
                    // (B) j-s > -1 => s < j+1
                    // (C), (D) - conditions involving t
                    let max_s = min(num_rows - i, j + 1);
                    // println!("i: {}, j: {}, max_s: {}", i, j,  max_s);
                    for s in 1..max_s {
                        // Now that we've chosen s, we have some restrictions on t...
                        //
                        // (A) j+t < num_cols => t < num_cols - j.
                        // (B) i+t < num_rows => t < num_rows - i.
                        // (C) i+s+t < num_rows => t < num_rows - i - s.
                        // (D) j-s+t < num_cols => t < num_cols - j + s.
                        //
                        // (A) => (D), so (D) can be omitted.
                        // (C) => (B), so (B) can be omitted.
                        let max_t = min(num_cols - j, num_rows - i - s);
                        // println!("s: {}, max_t: {}", s, max_t);
                        for t in 1..max_t {
                            if is_tree(input, i + s, j + t, num_cols)?
                                && is_tree(input, i + t, j - s, num_cols)?
                                && is_tree(input, i + s + t, j - s + t, num_cols)?
                            {
                                // println!("Checking ({}, {})-({}, {})-({}, {})-({}, {})", i, j, i+s, j+t, i+t, j-s, i+s+t, j-s+t);
                                square_counter += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(square_counter)
}

type OutputType = usize;
create_problem_boilerplate!(3);
set_up_example_tests!(3);
