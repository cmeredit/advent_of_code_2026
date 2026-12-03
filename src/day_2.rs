use anyhow::Context;
use std::cmp::Ordering;
use std::fs;
use crate::errors::InvalidPartError;

// For the sake of part 2, we re-order the program.
// The first position is r
// If at position x, the next best position y is the greatest position not exceeding x.
// In other words, put all the "r"s in front, and sort the rest in descending order.
const SPECIAL_ORDER: fn(&usize, &usize) -> Ordering = |x, x1| match (x, x1) {
    (0, _) => Ordering::Less,
    (_, 0) => Ordering::Greater,
    _ => x1.cmp(x),
};


#[allow(unused)]
pub fn run(part: u8) -> anyhow::Result<()> {
    // Grab the input as a string
    let input = fs::read_to_string("resources/day_2/input.txt")
        .context("Failed to open input.txt for current day")?;

    solve(&input[..])
        .map(|result| {
            // Consume the computed value here.
            println!("Result: {}", result);
        })
}


fn solve(input: &str) -> anyhow::Result<usize> {

    // Our input, but remapped to color index.
    let mut color_indices: Vec<usize> = input
        .bytes()
        .map(|input_byte| {
            // Automatically record the color index from the color string. E.g., r has color index 0
            "roygbv"
                .bytes()
                .position(|mapping_byte| mapping_byte == input_byte)
                .context(format!(
                    "Input byte not part of roygbv. Input byte: {}",
                    input_byte
                ))
        })
        .collect::<Result<Vec<usize>, anyhow::Error>>()?;

    // For the sake of part 2, we re-order the program.
    // The first position is r
    // If at position x, the next best position y is the greatest position not exceeding x.
    // In other words, put all the "r"s in front, and sort the rest in descending order.
    color_indices.sort_by(|x, x1| match (x, x1) {
        (0, _) => Ordering::Less,
        (_, 0) => Ordering::Greater,
        _ => x1.cmp(x),
    });
    // println!("{:?}", color_indices);

    // We're going to do something a little strange...
    // Instead of repeatedly adding offsets and trying to worry about modular math,
    // we're going to just count how many whole roygbv cycles we go through!
    // We'll then add any partial cycle we hit at the end.
    let pairs = color_indices.iter().zip(color_indices.iter().skip(1));
    // If we don't advance in color index, we must have gone through the entire cycle!
    let num_reversals = pairs
        .filter(|(cur_item, next_item)| cur_item >= next_item)
        .count()
        // ... And we need to check whether the very first move is a reversal.
        + if *color_indices.first().unwrap() == 0 {
        1
    } else {
        0
    };
    // As for the last index... We just add it to the result! E.g., if we end up on v, then
    // that's 5 further steps!
    let last_index = color_indices.last().unwrap();
    println!("Number of reversals: {}", num_reversals);
    println!("Last index: {}", last_index);

    println!("Total distance: {}", num_reversals * 6 + last_index);

    Ok(num_reversals * 6 + last_index)
}