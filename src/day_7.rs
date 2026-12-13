use crate::day_7::Instruction::{Absolute, Between, Extend, Relative};
use crate::{ProblemPart, create_problem_boilerplate};
use anyhow::{Context, bail};
use std::collections::{HashMap, HashSet};

pub struct Parameters {
    target_label: String,
}

fn from_part(part: ProblemPart) -> Parameters {
    match part {
        ProblemPart::One => Parameters {
            target_label: "SHOVEL".to_string(),
        },
        ProblemPart::Two => Parameters {
            target_label: "X".to_string(),
        },
    }
}

type Location = (isize, isize);
type Offset = (isize, isize);
#[derive(Debug, Clone, Eq, Hash, PartialEq)]
enum Instruction {
    Absolute(Location),
    Relative(Offset, String),
    Between(String, String),
    // A: Between(C, D) <=> D: Extend(C, A) <=> C: Extend(D, A)
    Extend(String, String),
}

fn parse_pair(input: &str) -> anyhow::Result<(isize, isize)> {
    let mut parts = input.split(",");

    let x: isize = parts
        .next()
        .context("Missing x coordinate")
        .and_then(|x| str::parse(x).context("x coordinate must be a number"))?;
    let y: isize = parts
        .next()
        .context("Missing y coordinate")
        .and_then(|y| str::parse(y).context("y coordinate must be a number"))?;

    Ok((x, y))
}

// input: unlabeled instruction string
fn parse_instruction(input: &str) -> anyhow::Result<Instruction> {
    let marker_char = *input.as_bytes().first().unwrap();
    match marker_char {
        b'a' => {
            // 'a't

            // Excise the "at " prefix
            let input = &input[3..];

            let (x, y) = parse_pair(input)?;

            Ok(Absolute((x, y)))
        }
        b'b' => {
            // 'b'etween

            // Excise the "between " prefix
            let input = &input[8..];

            let mut parts = input.split(" ");

            let first_label = parts
                .next()
                .expect("'Between' instruction needs first label");

            // skip the "and"
            parts.next();

            let second_label = parts
                .next()
                .expect("'Between' instruction needs second label");

            // Why are we converting to owned strings? I don't really know!
            // Probably don't need to at all.
            Ok(Between(first_label.to_string(), second_label.to_string()))
        }
        b'+' | b'-' => {
            let mut parts = input.split(" ");

            let offset = parts
                .next()
                .expect("'Relative' instruction needs coordinates");
            let offset = parse_pair(offset)?;

            // skip the "from"
            parts.next();

            let label = parts.next().expect("'Relative' instruction needs label");

            Ok(Relative(offset, label.to_string()))
        }
        _ => bail!("Invalid instruction marker character. Got: '{}'", input),
    }
}

struct LocationManager {
    instructions: HashMap<String, HashSet<Instruction>>,
    location_cache: HashMap<String, Location>,
}

impl LocationManager {
    fn try_insert(
        instructions: &mut HashMap<String, HashSet<Instruction>>,
        label: &str,
        instruction: &Instruction,
    ) {
        // If we've already found instructions for this label, add to the existing list
        if let Some(instruction_set) = instructions.get_mut(label) {
            instruction_set.insert(instruction.clone());
        } else {
            // otherwise, make a new set of instructions
            let mut instruction_set = HashSet::new();
            instruction_set.insert(instruction.clone());
            instructions.insert(label.to_string(), instruction_set);
        }
    }

    // input: \n separated list of labeled instructions
    fn new(input: &str) -> LocationManager {
        let mut instructions: HashMap<String, HashSet<Instruction>> = HashMap::new();

        input.split("\n").for_each(|labeled_instruction| {
            let first_space = labeled_instruction
                .find(" ")
                .expect("Input should have a label followed by a space.");
            let label = &labeled_instruction[..first_space];
            let instruction = &labeled_instruction[first_space + 4..];
            let instruction = parse_instruction(instruction).unwrap();

            Self::try_insert(&mut instructions, label, &instruction);

            match instruction {
                Relative((x, y), other_label) => {
                    Self::try_insert(
                        &mut instructions,
                        &other_label[..],
                        &Relative((-x, -y), label.to_string()),
                    );
                }
                // Okay, we're ready to deal with a between.
                Between(v, w) => {
                    // Insert both "Extend"s that correspond to the "Between"
                    // label: Between(v, w)
                    // <=> w: Extend(v, label)
                    // <=> v: Extend(w, label)
                    Self::try_insert(
                        &mut instructions,
                        &v[..],
                        &Extend(w.clone(), label.to_string()),
                    );
                    Self::try_insert(
                        &mut instructions,
                        &w[..],
                        &Extend(v.clone(), label.to_string()),
                    );
                }
                // Don't infer anything else from an "Absolute"
                // God forbid we freaking have to worry about matching absolutes.
                // E.g. "A=(1, 1)", "B=(1, 1)", so "A=B"
                // Oh my god, it better not make me fill in a "Relative" for every pair of absolutes
                // Actually, is that such a bad idea? Hmm.....
                //
                // Yes, it is such a bad idea. The only way to make one of these "Equals" instances
                // is to know the actual values of both components.
                _ => {}
            }
        });

        LocationManager {
            instructions,
            location_cache: HashMap::new(),
        }
    }

    fn evaluate_instruction(
        &mut self,
        instruction: &Instruction,
        context: (&HashSet<Instruction>, &HashSet<String>),
    ) -> anyhow::Result<Location> {
        let mut additional_instruction_context = HashSet::new();
        additional_instruction_context.insert(instruction.clone());
        let expanded_instruction_context = &context
            .0
            .union(&additional_instruction_context)
            .cloned()
            .collect::<HashSet<Instruction>>();

        let mut additional_label_context: HashSet<String> = HashSet::new();

        match instruction {
            Absolute((x, y)) => Ok((*x, *y)),
            Relative((x_off, y_off), label) => {
                additional_label_context.insert(label.clone());
                let expanded_label_context = &context
                    .1
                    .union(&additional_label_context)
                    .cloned()
                    .collect::<HashSet<String>>();

                // Doing some evil things with clone here.
                let (x, y) = self.compute_location(
                    label.clone(),
                    (expanded_instruction_context, expanded_label_context),
                )?;
                Ok((x + x_off, y + y_off))
            }
            Between(v, w) => {
                additional_label_context.insert(v.clone());
                let expanded_label_context = &context
                    .1
                    .union(&additional_label_context)
                    .cloned()
                    .collect::<HashSet<String>>();

                let (x_v, y_v) = self.compute_location(
                    v.clone(),
                    (expanded_instruction_context, expanded_label_context),
                )?;

                additional_label_context.clear();
                additional_label_context.insert(w.clone());
                let expanded_label_context = &context
                    .1
                    .union(&additional_label_context)
                    .cloned()
                    .collect::<HashSet<String>>();

                let (x_w, y_w) = self.compute_location(
                    w.clone(),
                    (expanded_instruction_context, expanded_label_context),
                )?;

                Ok(((x_v + x_w) / 2, (y_v + y_w) / 2))
            }
            Extend(v, w) => {
                additional_label_context.insert(v.clone());
                let expanded_label_context = &context
                    .1
                    .union(&additional_label_context)
                    .cloned()
                    .collect::<HashSet<String>>();

                let (x_v, y_v) = self.compute_location(
                    v.clone(),
                    (expanded_instruction_context, expanded_label_context),
                )?;

                additional_label_context.clear();
                additional_label_context.insert(w.clone());
                let expanded_label_context = &context
                    .1
                    .union(&additional_label_context)
                    .cloned()
                    .collect::<HashSet<String>>();

                let (x_w, y_w) = self.compute_location(
                    w.clone(),
                    (expanded_instruction_context, expanded_label_context),
                )?;

                // Extend(v, w) = v + 2(w-v) = 2w - v
                Ok((2 * x_w - x_v, 2 * y_w - y_v))
            }
        }
    }

    fn compute_location(
        &mut self,
        label: String,
        context: (&HashSet<Instruction>, &HashSet<String>),
    ) -> anyhow::Result<Location> {
        println!("\n\nTrying to compute: {}", label);
        println!("Current instructions context:\n{{");
        for x in context.0 {
            println!("\t{:?},", *x);
        }
        println!("}}");
        println!("Current labels context:\n{{");
        for x in context.1 {
            println!("\t{:?},", *x);
        }
        println!("}}");

        // If we've already computed this location, just fetch it
        if let Some(cached_loc) = self.location_cache.get(&label) {
            return Ok(*cached_loc);
        }

        // Otherwise, we need to compute the value, cache it, and return it.
        let instructions = self
            .instructions
            .get(&label)
            .context("No instructions found for this label")?;
        // In order to prevent loops, the only valid instructions are those we haven't already
        // started trying to compute.
        let instructions = instructions - context.0;

        let instructions = instructions.iter().filter(|x1| {match *x1 {
            Absolute(_) => {true}
            Relative(_, other_label) => {!context.1.contains(other_label)}
            Between(v, w) => {!context.1.contains(v) || !context.1.contains(w)}
            Extend(v, w) => {!context.1.contains(v) || !context.1.contains(w)}
        }
        }).cloned().collect::<HashSet<Instruction>>();

        // If we're out of instructions that could compute this label, report failure
        if instructions.is_empty() {
            bail!("No valid instructions remain in this context.")
        }

        // We have some candidate instructions left.
        // For each one, let's try to evaluate the instruction in the same context.
        //
        // todo: Prefer "Absolute" instructions, then "Relative", then "Between"
        for instruction in instructions {
            println!("Next instruction: {:?}", instruction);
            // If the current computation path resolves, cache the value and return it.
            if let Ok(location) = self.evaluate_instruction(&instruction, context) {
                self.location_cache.insert(label, location);
                return Ok(location);
            } else {
                println!("Instruction {:?} was a failing branch", instruction);
            }
        }

        println!("Could not compute {}", label);
        bail!("All computation paths are infeasible.")
    }
}

fn solve(input: String, _parameters: Parameters) -> anyhow::Result<Location> {
    let mut location_manager = LocationManager::new(&input[..]);

    println!("Location manager:");
    for (label, instruction) in &location_manager.instructions {
        println!("{}: {:?}", label, instruction);
    }

    let initial_instruction_context = HashSet::new();
    let initial_label_context = HashSet::new();

    location_manager.compute_location(
        _parameters.target_label.parse().unwrap(),
        (&initial_instruction_context, &initial_label_context),
    )
}

type OutputType = Location;
create_problem_boilerplate!(7);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io_util::tests::get_examples;

    fn test_examples<P: ProblemParameters, S: ProblemSolution<P, Location>>(part: ProblemPart) {
        let filename = &format!("resources/day_{}/part {} examples.txt", P::get_day(), part);
        let examples = get_examples(filename, |x| {
            let mut parts = x.split(",");
            let x: isize = str::parse(parts.next().expect("There should be an x coordinate"))
                .expect("x should be a number");
            let y: isize = str::parse(parts.next().expect("There should be a y coordinate"))
                .expect("y should be a number");
            (x, y)
        });
        for (input, output) in examples {
            assert_eq!(S::solve(input, P::from_part(part.clone())).unwrap(), output);
        }
    }

    #[test]
    fn pt1_examples() {
        test_examples::<Parameters, Solution>(ProblemPart::One);
    }
    #[test]
    fn pt2_examples() {
        test_examples::<Parameters, Solution>(ProblemPart::Two);
    }
}
