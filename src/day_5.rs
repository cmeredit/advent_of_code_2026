use crate::{ProblemPart, create_problem_boilerplate, set_up_example_tests};
use anyhow::{Context, bail};
use std::collections::HashSet;

pub struct Parameters {
    max_presses: Option<usize>,
}

fn from_part(part: ProblemPart) -> Parameters {
    match part {
        ProblemPart::One => Parameters {
            max_presses: Some(3),
        },
        ProblemPart::Two => Parameters { max_presses: None },
    }
}

// Given a set of buttons S and number n, we want to evaluate all sequences of button presses
// of length n or less. We have a natural function
//
// eval: FinSeq(S) \to \nat
//
// that evaluates a sequence of presses. We also have a function
//
// apply: FinSeq(S) \times \nat \to \nat
//
// that applies a sequence of presses given a buffered number.
//
// For example, eval(([1], [2], [3])) = 123 and apply(([oct]), 31) = 25 (since programmers
// can't tell Halloween from Christmas, hehehe).
//
// Anyway, the conceptual framework I have is that we're computing
// eval(S^0 \cup S^1 \cup \dots \cup S^n) \subseteq \nat
// and then doing something with it, e.g., summing it. Note that this means we don't count repeats,
// as specified in part 1.
//
// There is a connection between eval and apply we can use, which is that evaluating an entire
// sequence is the same as evaluating the head, then applying the tail to the result. With greater
// clarity:
//
// eval(([x])) = apply(([x]), 0)
// eval(([x], remaining)) = apply(remaining, 0)
//
// This suggests an algorithm. In order to compute eval(Seq<=n(S)), we could just start with set
// {0}, and at each stage, apply each of the button presses to it until we've applied 3! Assuming
// we allow for a "nil" operation or a "constant 0" operation, whatever we like more.
//
// R_0 := {0}
// R_{n+1} := apply(S \times R_n)
//
// In the last line, think "For any op \in S and nat \in R_n, compute apply(([op]), nat) and collect
// the results".
//
// This is a bottom-up approach, starting from a set of computable values, and going from there!
// This will work, but I wonder if there aren't other, better approaches. A top-down approach scares
// me, because we'd have to do something like: "Given a number, decide whether it can be computed
// with these buttons in at most n presses". That is at least decidable, but I think if you take off
// the "at most n presses" part, it's undecidable (I suspect you can reduce SAT to this).
//
// Another approach would be to reason about how these button presses interact with each other
// or influence the final sum. I am hesitant to approach things in this way because the
// problem requirements may change! Part 2 may come around and ask for the product of all the
// numbers, for example! So thinking about what part-specific tricks we could perform seems
// suspicious to me.
//
// I think the thing I'm really worried about is lost work through numbers that can be represented
// in multiple ways. I think that's a trap though. |Seq<=n(S)| = (|S|^{n+1}-1)/(n-1) \in O(|S|^n).
// I can see |S| increasing, but I don't really expect n to increase? Part 2 might hit us with
// "Okay, now do it for these million buttons lol"
// but I think that will be hard for any algorithm, and a nice solution always exists (for these
// problems).

// All button types
#[derive(Debug, Clone, PartialEq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Map { from: usize, to: usize },
    Octal,
    Backspace,
}

// Here's a question: Do we do things the easy way, and just convert everything to/from strings?
// Or do we do things the hard way, and keep it all in terms of math wherever possible?
// The "just math" is sometimes faster, sometimes slower. But it's nice to learn, I guess?
// In other words, figuring out how to solve these problems with "just math" is a fun exercise.
// Probably won't be the best for production code, but it's the best for this hobby.
fn apply(op: &Button, x: usize) -> usize {
    match op {
        Button::Append(a) => {
            let num_digits = if x == 0 { 1 } else { a.ilog10() + 1 };
            let x_shifted = x * 10usize.pow(num_digits);
            x_shifted + a
        }
        Button::Multiply(a) => x * a,
        // integer division
        Button::Divide(a) => x / a,
        // Honestly... This one seems really stupid to try to do with "just math"
        // I think we should just use the nice string replace functionality. Shrug.
        Button::Map { from, to } => {
            let x = x.to_string();
            let from = from.to_string();
            let to = to.to_string();
            let x = x.replace(&from[..], &to[..]);
            // We control how x was built, so... Hopefully we don't screw this up!
            // This is not a situation where we can pass an error back. If parse returns an error,
            // it's up to us to rewrite the code, not up to the caller to handle it.
            str::parse(&x[..]).unwrap()
        }
        Button::Octal => {
            // Manually grab the octal "digits" from the number
            // Note: this puts the digits in reverse order!
            let mut octal_digits: Vec<usize> = vec![];
            let mut remaining_decimal = x;
            while remaining_decimal > 0 {
                octal_digits.push(remaining_decimal % 8);
                remaining_decimal /= 8;
            }

            // Manually re-assemble the number, treating the octal digits as decimal digits
            // We want to handle the most significant digit first, so we undo the reversal from
            // above
            let mut result_decimal = 0usize;
            for octal_digit in octal_digits.iter().rev() {
                result_decimal *= 10;
                result_decimal += octal_digit;
            }

            result_decimal
        }
        // integer division
        Button::Backspace => x / 10,
    }
}

// Attempts to extract a button from the given string
fn get_button(button_string: &str) -> anyhow::Result<Button> {
    let button_string_length = button_string.len();
    match button_string.as_bytes().get(1) {
        Some(byte_ref) => match *byte_ref {
            b'*' => {
                let inner = &button_string[2..(button_string_length - 1)];
                Ok(Button::Multiply(
                    str::parse(inner).context(format!("Tried to parse usize from {}", inner))?,
                ))
            }
            b'/' => {
                let inner = &button_string[2..(button_string_length - 1)];
                Ok(Button::Divide(
                    str::parse(inner).context(format!("Tried to parse usize from {}", inner))?,
                ))
            }
            b'o' => {
                if button_string == "[oct]" {
                    Ok(Button::Octal)
                } else {
                    bail!(format!(
                        "{} looks similar to [oct], but is invalid",
                        button_string
                    ))
                }
            }
            b'b' => {
                if button_string == "[bksp]" {
                    Ok(Button::Backspace)
                } else {
                    bail!(format!(
                        "{} looks similar to [bksp], but is invalid",
                        button_string
                    ))
                }
            }
            _ => {
                let maybe_append: Result<usize, _> =
                    str::parse(&button_string[1..(button_string_length - 1)]);
                match maybe_append {
                    // Okay! The entire interior of the button string was a number. Yay!
                    Ok(arg) => Ok(Button::Append(arg)),
                    // The interior of the string is not a number, but might be a valid mapping string
                    Err(_) => {
                        let mut parts = button_string.split("->");
                        let first_part = parts.next().map(|substring| &substring[1..]);
                        let second_part = parts
                            .next()
                            .map(|substring| &substring[..(substring.len() - 1)]);
                        match (first_part, second_part) {
                            (Some(a), Some(b)) => {
                                let from = str::parse(a)
                                    .context(format!("Tried to parse usize from {}", a))?;
                                let to = str::parse(b)
                                    .context(format!("Tried to parse usize from {}", b))?;
                                Ok(Button::Map { from, to })
                            }
                            _ => bail!(
                                "{} looks similar to [A] or [A->B], but is invalid",
                                button_string
                            ),
                        }
                    }
                }
            }
        },
        None => bail!("The empty string is an invalid button representation."),
    }
}
fn parse_input(input: String) -> anyhow::Result<Vec<Button>> {
    let components = input.split(" ");
    components.map(get_button).collect()
}

fn apply_sets(ops: &[Button], vals: &HashSet<usize>) -> HashSet<usize> {
    // Apply all operations to all values
    let new_vals = vals.iter().flat_map(|x| {
        ops.iter()
            .map(|op| apply(op, *x))
            .collect::<HashSet<usize>>()
    });

    // Limit outputs to 4 digits or fewer
    new_vals.filter(|x| *x < 10000).collect::<HashSet<usize>>()
}

fn solve(input: String, parameters: Parameters) -> anyhow::Result<usize> {
    let buttons = parse_input(input).context("Could not parse input")?;

    let mut results: HashSet<usize> = HashSet::new();
    results.insert(0);

    match parameters.max_presses {
        // We have a max number of presses! Apply exactly that amount, accumulating the results
        Some(max_presses) => {
            for _ in 0..max_presses {
                results = &results | &apply_sets(&buttons, &results);
            }
        }
        // We don't have a max number of presses!
        // We'll just loop until we stop getting new numbers.
        // Let's be clever and only apply our operations to *new* values.
        None => {
            let mut queue = results.clone();

            while !queue.is_empty() {
                // Consume everything in the queue, and refill it with results, all in one move.
                queue = apply_sets(&buttons, &results);
                // Remove anything already seen from the queue.
                // This prepares the queue for the next iteration.
                queue = &queue - &results;

                // Don't forget to add the new elements to the results!
                // Make sure to add them *after* you take all the previous results out of the queue :)
                results = &results | &queue;
            }
        }
    }

    Ok(results.iter().sum())
}

type OutputType = usize;
create_problem_boilerplate!(5);
set_up_example_tests!(5);

#[cfg(test)]
mod other_tests {
    use super::*;

    #[test]
    fn button_parsing() {
        assert_eq!(get_button("[6767]").unwrap(), Button::Append(6767));
        assert_eq!(get_button("[*123]").unwrap(), Button::Multiply(123));
        assert_eq!(get_button("[/123]").unwrap(), Button::Divide(123));
        assert_eq!(
            get_button("[123->456]").unwrap(),
            Button::Map { from: 123, to: 456 }
        );
        assert_eq!(get_button("[oct]").unwrap(), Button::Octal);
        assert_eq!(get_button("[bksp]").unwrap(), Button::Backspace);
    }

    #[test]
    fn apply_examples() {
        assert_eq!(apply(&Button::Append(3), 0), 3);
        assert_eq!(apply(&Button::Append(3), 3), 33);
        assert_eq!(apply(&Button::Multiply(11), 0), 0);
        assert_eq!(apply(&Button::Multiply(11), 123), 1353);
        assert_eq!(apply(&Button::Divide(7), 118), 16);
        assert_eq!(apply(&Button::Divide(7), 16), 2);
        assert_eq!(apply(&Button::Map { from: 1, to: 8 }, 101), 808);
        assert_eq!(apply(&Button::Map { from: 0, to: 8 }, 0), 8);
        assert_eq!(apply(&Button::Octal, 25), 31);
        assert_eq!(apply(&Button::Octal, 123), 173);
        assert_eq!(apply(&Button::Octal, 173), 255);
        assert_eq!(apply(&Button::Backspace, 7), 0);
        assert_eq!(apply(&Button::Backspace, 26), 2);
        assert_eq!(apply(&Button::Backspace, 2), 0);
    }
}
