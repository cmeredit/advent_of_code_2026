use crate::errors::InvalidPartError;
use anyhow::Context;
use std::cmp::Ordering;
use std::fs;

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

    match part {
        1 => solve::<fn(&usize, &usize) -> Ordering>(&input[..], None),
        2 => solve(&input[..], Some(SPECIAL_ORDER)),
        _ => Err(InvalidPartError).context(format!("Invalid part: {}", part)),
    }
    .map(|result| {
        // Consume the computed value here.
        println!("Result: {}", result);
    })
}

fn solve<F>(input: &str, ordering: Option<F>) -> anyhow::Result<usize>
where
    F: FnMut(&usize, &usize) -> Ordering,
{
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

    // If an ordering was supplied, reorder the indices. Otherwise, do nothing.
    if let Some(ord) = ordering {
        color_indices.sort_by(ord)
    }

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
    let total_distance = num_reversals * 6 + last_index;

    Ok(total_distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pt1_ex1() {
        assert_eq!(
            solve::<fn(&usize, &usize) -> Ordering>("obbvb", None).unwrap(),
            16
        );
    }
    #[test]
    fn pt1_ex2() {
        assert_eq!(
            solve::<fn(&usize, &usize) -> Ordering>("roygbv", None).unwrap(),
            11
        );
    }
    #[test]
    fn pt1_ex3() {
        assert_eq!(
            solve::<fn(&usize, &usize) -> Ordering>("vbgyor", None).unwrap(),
            30
        );
    }
    #[test]
    fn pt1_ex4() {
        assert_eq!(
            solve::<fn(&usize, &usize) -> Ordering>("vvvvvv", None).unwrap(),
            35
        );
    }
    #[test]
    fn pt2_ex1() {
        assert_eq!(solve("rybryb", Some(SPECIAL_ORDER)).unwrap(), 32);
    }
    #[test]
    fn pt2_ex2() {
        assert_eq!(solve("vrvbvg", Some(SPECIAL_ORDER)).unwrap(), 33);
    }
    #[test]
    fn pt2_ex3() {
        assert_eq!(solve("groovyyoyo", Some(SPECIAL_ORDER)).unwrap(), 55);
    }
    #[test]
    fn pt2_ex4() {
        assert_eq!(
            solve("roygbvroygbvroygbv", Some(SPECIAL_ORDER)).unwrap(),
            103
        );
    }
}
