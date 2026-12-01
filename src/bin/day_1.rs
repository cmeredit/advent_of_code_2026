use std::collections::HashMap;
use std::fs;

fn main() {
    // Grab the input as a string
    let input = match fs::read_to_string("resources/day_1/input.txt") {
        Ok(str) => str,
        Err(e) => {
            eprintln!("Couldn't read input file. Error: {}", e);
            return;
        }
    };

    // Count the IDs
    let mut counts = HashMap::new();
    for id in input.split_whitespace() {
        let id: u32 = str::parse(id).unwrap();
        let count = counts.entry(id).or_insert(0);
        *count += 1;
    }

    // Get the key/value pairs in a vec so we can sort
    let mut counts: Vec<(u32, i32)> = counts.into_iter().collect();

    // Sort in descending/ascending order for parts 1/2
    counts.sort_by(|(_, c1), (_, c2)| {c2.cmp(c1)});
    // counts.sort_by(|(_, c1), (_, c2)| c1.cmp(c2));

    // Multiply the first 3 IDs
    let mut id_acc: u32 = 1;
    for (id, count) in counts.iter().take(3) {
        id_acc *= id;
        println!("ID {}: Count {}", id, count);
    }

    // Report the results.
    println!("Product: {}", id_acc);
}
