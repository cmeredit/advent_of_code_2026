use crate::{ProblemPart, create_problem_boilerplate, set_up_example_tests};

pub struct Parameters {
    remove_newlines: bool,
}

fn from_part(part: ProblemPart) -> Parameters {
    // Sort in descending/ascending order for parts 1/2
    match part {
        ProblemPart::One => Parameters {
            remove_newlines: false,
        },
        ProblemPart::Two => Parameters {
            remove_newlines: true,
        },
    }
}

// Checks whether "input" can be represented with an instructions pattern of length `pattern_length`
//
// For example, check_for_pattern("?vr", 2) should produce true (pattern "rv").
// For example, check_for_pattern("rgb", 2) should produce false ("r" != "b").
// For any string str of length n, check_for_pattern(str, n) should produce true.
fn check_for_pattern(input: &str, pattern_length: usize) -> bool {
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
    //
    // The only thing I'm skeptical about with this is the strange memory access pattern.
    // The "by rows" approach would probably be cleaner?
    // The cleanest approach would be to have a running "candidate pattern" and just iterate
    // over the entire string once. Uh... maybe I should do that lol. It is pretty clean.

    let column_length = input.len() / pattern_length;
    // The input string length may not be a multiple of pattern length
    let num_columns_last_row = input.len() % pattern_length;
    for column in 0..pattern_length {
        // We'll keep track of whether a character has already been asserted for this column.
        let mut asserted_character = None;
        // Careful! Since the input string length may not be a multiple of the pattern length,
        // we need to be careful about the last row.
        let this_column_length = column_length + if column < num_columns_last_row { 1 } else { 0 };
        for row in 0..this_column_length {
            let candidate_character = *input
                .as_bytes()
                .get(row * pattern_length + column)
                .expect("Row and column should be in bounds.");
            // If we're trying to assert a character in the pattern...
            if candidate_character != b'?' {
                // If we've already accepted a character...
                if let Some(accepted_character) = asserted_character {
                    // ... and the candidate doesn't match it, there can be no pattern.
                    if accepted_character != candidate_character {
                        return false;
                    }
                } else {
                    // Otherwise, we can accept the candidate
                    asserted_character = Some(candidate_character);
                }
            }
        }
    }

    // We have discovered nothing that would prevent a pattern of this length
    true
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

fn solve(input: String, parameters: Parameters) -> anyhow::Result<usize> {
    let result = if parameters.remove_newlines {
        let input = input.replace("\n", "");
        get_pattern_length(&input[..])
    } else {
        let inputs = input.split("\n");
        inputs.map(get_pattern_length).sum()
    };

    Ok(result)
}

type OutputType = usize;
create_problem_boilerplate!(4);
set_up_example_tests!(4);
