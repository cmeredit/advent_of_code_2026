use std::fs;

fn main() {
    // Grab the input as a string
    let input = match fs::read_to_string("resources/day_2/input.txt") {
        Ok(str) => str,
        Err(e) => {
            eprintln!("Couldn't read input file. Error: {}", e);
            return;
        }
    };

    // Our input, but remapped to color index.
    let color_indices: Vec<usize> = input.bytes().map(|input_byte| {
        // Automatically record the color index from the color string. E.g., r has color index 0
        "roygbv".bytes().position(|mapping_byte| {
            mapping_byte == input_byte }).unwrap()
    }).collect();


    // We're going to do something a little strange...
    // Instead of repeatedly adding offsets and trying to worry about modular math,
    // we're going to just count how many whole roygbv cycles we go through!
    // We'll then add any partial cycle we hit at the end.
    let pairs = color_indices.iter().zip(color_indices.iter().skip(1));
    // If we don't advance in color index, we must have gone through the entire cycle!
    let num_reversals = pairs.filter(|(cur_item, next_item)| {
        cur_item >= next_item
    }).count();
    // As for the last index... We just add it to the result! E.g., if we end up on v, then
    // that's 5 further steps!
    let last_index = color_indices.last().unwrap();

    println!("Total distance: {}", num_reversals * 6 + last_index);
}