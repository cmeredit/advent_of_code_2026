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
            println!("Mapping byte: {}, Input byte: {}", mapping_byte, input_byte);
            mapping_byte == input_byte }).unwrap()
    }).collect();

    // Print a quick sample.
    let sample: Vec<usize> = color_indices.into_iter().take(10).collect();
    println!("{:?}", sample);
}