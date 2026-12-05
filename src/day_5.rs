use crate::{ProblemPart, problem};
use anyhow::{Context, bail};
use std::num::ParseIntError;

pub struct Parameters {}

fn from_part(part: ProblemPart) -> Parameters {
    Parameters {}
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

fn apply(op: Button, x: usize) -> usize {
    match op {
        _ => todo!(),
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
                if (button_string == "[oct]") {
                    Ok(Button::Octal)
                } else {
                    bail!(format!(
                        "{} looks similar to [oct], but is invalid",
                        button_string
                    ))
                }
            }
            b'b' => {
                if (button_string == "[bksp]") {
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
    todo!()
}

fn solve(input: String, parameters: Parameters) -> anyhow::Result<usize> {
    Ok(0)
}

problem!(5);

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
}
