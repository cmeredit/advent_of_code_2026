use crate::day_6::OutputType::Coordinate;
use crate::{ProblemPart, create_problem_boilerplate};
use anyhow::{Context, bail};
use std::collections::HashSet;

pub struct Parameters {
    part: ProblemPart,
}

fn from_part(part: ProblemPart) -> Parameters {
    Parameters { part }
}

// Unfortunately, I'm on vacation and have to hop on a train soon, so I can't really
// spend the time *right now* to make this nice.
// I think I'm going to do the silly, obvious, thing and just get the problem does as fast as I can.
//
// The "silly obvious" thing here is to just set up a(n un?)directed graph, build it according
// to the problem input, and gradually mark the distance each node has from the edge.
//
// Then find the highest distance node.
//
// A node can be recognized as "on the edge" by having <=3 neighbors. Their non-edge neighbors
// have distance 1, their non-edge non-dist-1 neighbors have distance 2, etc.

// Since a node is uniquely identified by its ID, we're going to do something a little sketchy
// (just to get things done, of course. I never write sketchy code professionally).
// Specifically, instead of worrying about an Arc<Node>, we're going to just represent our graph
// as a:
// Vec<Node>
// and identify each node with its index. I.e, Node 1 will be whatever is at the start of the vec.
//
// Actually, we don't need to care about relative orientation for any of this! For our description
// of edge distance, we make no reference to up/down/left/right, just neighbor counts and neighbor
// existence.
#[derive(Clone, Debug)]
struct Node {
    edge_distance: Option<usize>,
    coordinates: Option<LightCoordinate>,
    neighbors: HashSet<usize>,
}

impl Node {
    fn new() -> Node {
        Node {
            edge_distance: None,
            coordinates: None,
            neighbors: HashSet::new(),
        }
    }

    fn insert_neighbor(&mut self, neighbor: usize) {
        self.neighbors.insert(neighbor);
    }
}

// Determining the number of nodes in the graph is nontrivial. A node may only be
// referenced by other nodes, and may never appear on the LHS of the input. For example, imagine
// we're describing the grid
//
// 1 - 2
// |   |
// 3 - 4
//
// We might write an input like:
//
// 2-1,4
// 3-1,4
//
// So there are 4 nodes, but the highest LHS is 3.
// Abusing language:Nodes 1 and 4 are only ever values, not keys.
fn get_num_nodes(input: &str) -> anyhow::Result<usize> {
    // We don't care about the difference between left and right sides of input lines in this fn
    // A little trick we can do is replace every separator with the line separator.
    let input = input.replace("-", "\n").replace(",", "\n");
    let nodes = input
        .split("\n")
        .map(|x| str::parse::<usize>(x).context("Input string must parse to usize"));

    // Convert the Iter<anyhow::Result<usize>> to Vec<usize> and find the max
    let result = nodes.collect::<anyhow::Result<Vec<usize>>>()?;
    let result = result.iter().max().copied();
    result.context("Input has no max ID!")
}

fn parse_graph(input: &str) -> anyhow::Result<Vec<Node>> {
    let num_nodes = get_num_nodes(input)?;
    let mut graph = vec![Node::new(); num_nodes];

    let lines = input.split("\n");
    // Each line is formatted as [node a]-[node b_1],[node b2],...
    // E.g., "7-1,4,8"
    // This indicates a connection between [node a] and each [node b_i]
    lines.for_each(|line| {
        let mut parts = line.split("-");
        let key = parts.next().context("Line is missing its parts!").unwrap();
        let values = parts.next().context("Line is missing its parts!").unwrap();
        for val in values.split(",") {
            let key: usize = str::parse(key).expect("Short on time, sorry");
            let val: usize = str::parse(val).expect("Short on time, sorry");

            // Set neighbor relation!
            let key_node: &mut Node = graph
                .get_mut(key - 1)
                .expect("Node key must be between 1 and the number of nodes.");
            key_node.insert_neighbor(val);
            let val_node: &mut Node = graph
                .get_mut(val - 1)
                .expect("Node key must be between 1 and the number of nodes.");
            val_node.insert_neighbor(key);
        }
    });
    Ok(graph)
}

// I'm very weirded out by my OutputType enum paired with these types.
// Rust doesn't seem to have an Either type, which is what I'm really going for.
// But you can't use an enum member as a type!
//
// To be fair, it does have an Either<U, V> enum, but the problem remains!
type LightID = usize;
type LightCoordinate = (isize, isize);
type LightPlacement = (LightID, LightCoordinate);
type OrientationTarget = (Vec<LightPlacement>, LightID);

// Given the input string, initializes all the nodes and hooks them together.
// Part 2 also specifies the coordinates of certain lights, so we need to deal with that too.
fn parse_input(
    input: &str,
    problem_part: &ProblemPart,
) -> anyhow::Result<(Vec<Node>, Option<OrientationTarget>)> {
    let mut input_parts = input.split("|\n");
    let graph_input = input_parts.next().context("Input should be nonempty.")?;
    let graph = parse_graph(graph_input)?;

    match problem_part {
        // For part one, we don't care about the rest of the input
        ProblemPart::One => Ok((graph, None)),
        // For part two, we need to get some additional details
        ProblemPart::Two => {
            let placements = input_parts
                .next()
                .context("Placements must be supplied in part 2.")?;
            let target_light: LightID = input_parts
                .next()
                .context("Target light ID must be supplied in part 2")
                .and_then(|inner| str::parse(inner).context("Target light ID must be a number"))?;

            // I really need to learn Serde. This is just ridiculous.
            // I'd say this is "unacceptable", but I need to get to the other problems by the
            // end of today.
            let placements: anyhow::Result<Vec<LightPlacement>> = placements
                .split("\n")
                .map(|placement| {
                    let mut placement_parts = placement.split("-");

                    // Try to get the light ID. If it's missing or not a number, we get an error.
                    let id: anyhow::Result<LightID> = placement_parts
                        .next()
                        .context("Missing light ID.")
                        .and_then(|t| str::parse(t).context("Light ID is invalid."));

                    let coord: anyhow::Result<LightCoordinate> = {
                        let coordinate_part =
                            placement_parts.next().context("Missing light coordinates.");

                        coordinate_part.and_then(|coordinate_string| {
                            let mut coordinates = coordinate_string.split(",");
                            let x: anyhow::Result<isize> = coordinates
                                .next()
                                .context("Missing x coordinate")
                                .and_then(|t| str::parse(t).context("x coordinate is invalid."));
                            let y: anyhow::Result<isize> = coordinates
                                .next()
                                .context("Missing y coordinate")
                                .and_then(|t| str::parse(t).context("y coordinate is invalid."));

                            match (x, y) {
                                (Ok(x), Ok(y)) => Ok((x, y)),
                                _ => bail!("Invalid or missing x or y coordinate"),
                            }
                        })
                    };

                    match (id, coord) {
                        (Ok(id), Ok(coord)) => Ok((id, coord)),
                        // I'm so freaking tired
                        _ => bail!("ID or coordinate is missing or invalid"),
                    }
                })
                .collect();
            // The compiler needs a little help with the type annotations.
            // Let's just give it an easier time and separate the ? line.
            let placements = placements?;

            // hehehe we finally did it
            Ok((graph, Some((placements, target_light))))
        }
    }
}

fn mark_edge_distances(graph: &mut [Node]) {
    let mut queue: HashSet<usize> = HashSet::from_iter(0..graph.len());

    {
        for node_index in 0..graph.len() {
            let node = graph.get_mut(node_index).expect("Sorry!");
            if node.neighbors.len() < 4 {
                node.edge_distance = Some(0);
                queue.remove(&node_index);
            }
        }
    }

    while !queue.is_empty() {
        // Instead of mutating while we iterate (duh, bad idea), let's record what mutations
        // we need to make, and then make them all at once later...
        let mut update_queue: HashSet<(usize, usize)> = HashSet::new();

        // Mark whatever distances we can
        for node_index in queue.clone() {
            // Get the node with unknown edge distance
            let node = graph.get(node_index).expect("Sorry!");

            // Grab all neighbor distances
            let neighbor_indices = node.neighbors.clone();
            let neighbor_distances: Vec<usize> = neighbor_indices
                .iter()
                .flat_map(|x_ref| graph.get((*x_ref) - 1).unwrap().edge_distance)
                .collect();

            if !neighbor_distances.is_empty() {
                // If we have a neighbor with a marked distance, grab it with wild abandon.
                // Wild abandon came back and bit us! Because we are mutating the graph while
                // iterating over it, of course we can't just take any old neighbor distance.
                let neighbor_edge_dist = neighbor_distances.first().unwrap();
                update_queue.insert((node_index, neighbor_edge_dist + 1));
                queue.remove(&node_index);
            }
        }

        // Now that we're done grabbing this set of edge distances, apply them!
        for (node_index, edge_dist) in update_queue {
            graph.get_mut(node_index).expect("Sorry!").edge_distance = Some(edge_dist);
        }
    }
}

// In part 2, we need to orient and place our light grid
//
// The first thing that comes to my mind is to assign an arbitrary consistent placement of the grid.
// E.g., place any corner at the origin, place any edge along the x-axis,
// and derive coords from there.
//
// After that point, we just need to apply an affine transformation to our grid.
//
// I think that to do this, we can decompose the 3 light coordinates into a translation and
// linear transformation.
// We first translate our arbitrary grid so that light 1 is at the origin, apply that linear
// transformation, and then apply the translation to position light 1 correctly.
fn assign_arbitrary_coordinates(graph: &mut [Node]) {
    // Get the index of a corner node
    // println!("Finding a corner node.");
    let mut corner_index = 0usize;
    for node_index in 0..graph.len() {
        if graph.get(node_index).unwrap().neighbors.len() == 2 {
            corner_index = node_index;
            break;
        }
    }

    // println!("Choosing 'x' and 'y' neighbors.");
    // Get the indices of the 2 neighbors of our corner.
    // It doesn't matter which one we call "x" and which one we call "y"
    let mut x_neighbor;
    let mut y_neighbor;
    {
        let corner = graph.get_mut(corner_index).unwrap();
        corner.coordinates = Some((0, 0));
        let mut neighbors = corner.neighbors.iter();
        x_neighbor = *neighbors.next().unwrap();
        y_neighbor = *neighbors.next().unwrap();
    }

    // println!("Assigning coordinates to the bottom edge.");
    // Assign coordinates to everything on the bottom (y=0) edge
    let mut x = 1isize;
    // Loop until we get to the next corner.
    loop {
        // Update the current node
        {
            let current_node = graph.get_mut(x_neighbor - 1).unwrap();
            current_node.coordinates = Some((x, 0));
            x += 1;
        }
        // Find the next node
        // To do this, we examine the neighbors, and find one that lacks coordinates and
        // is on the edge
        //
        // Alternatively, if we're at another corner, we're done!
        let current_node = graph.get(x_neighbor - 1).unwrap();
        let neighbors = &current_node.neighbors;

        // We're at a corner, so there is nowhere else to go!
        if neighbors.iter().count() == 2 {
            break;
        }

        x_neighbor = *neighbors
            .iter()
            .find(|neighbor_id| {
                let neighbor = graph.get(**neighbor_id - 1).unwrap();
                neighbor.coordinates.is_none() && neighbor.neighbors.len() < 4
            })
            .unwrap();
    }

    // println!("Assigning coordinates to the left edge.");
    // Assign coordinates to everything on the left (x=0) edge
    let mut y = 1isize;
    // Loop until we get to the next corner.
    loop {
        // Update the current node
        {
            let current_node = graph.get_mut(y_neighbor - 1).unwrap();
            current_node.coordinates = Some((0, y));
            y += 1;
        }
        // Find the next node
        // To do this, we examine the neighbors, and find one that lacks coordinates and
        // is on the edge
        //
        // Alternatively, if we're at another corner, we're done!
        let current_node = graph.get(y_neighbor - 1).unwrap();
        let neighbors = &current_node.neighbors;

        // We're at a corner, so there is nowhere else to go!
        if neighbors.iter().count() == 2 {
            break;
        }

        y_neighbor = *neighbors
            .iter()
            .find(|neighbor_id| {
                let neighbor = graph.get(**neighbor_id - 1).unwrap();
                neighbor.coordinates.is_none() && neighbor.neighbors.len() < 4
            })
            .unwrap();
    }

    // println!("Graph after marking edges:");
    // for node_index in 0..graph.len() {
    //     println!("{}: {:?}", node_index + 1, graph.get(node_index).unwrap());
    // }
    // panic!();
    // println!("Filling in the interior coordinates.");
    // let num_nodes_to_fill: f64 = graph.len() as f64;
    // let mut num_nodes_filled = 0f64;
    // Now that we have edges, we can guarantee that the whole grid will eventually be filled.
    // I'm going to do this like an idiot, and just loop over the whole grid until everything is
    // filled
    //
    // It would be much better to maintain a queue of nodes that can have their coordinates filled.
    // That would take us from O(n^2) to O(n).
    //
    // I've dug myself so deep at this point that I just want to get through this problem, though.
    loop {
        // What the hell! It turns out that not all IDs are actually connected to anything! 1681-2025 don't actually exist!
        // If we had actually validated IDs <-> indices, we would have noticed this.
        // Also, if we had actually gone with the queue approach, we wouldn't have been stuck in this infinite loop.
        //
        // I guess we'll just ignore those isolated, nonexistent, nodes :(
        let mut empty_node_found = false;

        // For each empty node in the graph, try to fill its coordinates
        for node_index in 0..graph.len() {
            let node = graph.get(node_index).unwrap();
            if node.coordinates.is_none() && !node.neighbors.is_empty() {
                empty_node_found = true;

                // Check whether we can determine the coordinates of this node.
                let neighbors_with_coordinates: Vec<usize> = node
                    .neighbors
                    .iter()
                    .filter(|neighbor| graph.get(**neighbor - 1).unwrap().coordinates.is_some())
                    .copied()
                    .collect();

                // Loop invariant (trust me lel): If an empty node has 2 full neighbors, they're in different directions
                if neighbors_with_coordinates.len() == 2 {
                    // num_nodes_filled += 1f64;
                    let n1 = graph
                        .get(neighbors_with_coordinates.first().unwrap() - 1)
                        .unwrap();
                    let n2 = graph
                        .get(neighbors_with_coordinates.get(1).unwrap() - 1)
                        .unwrap();

                    let (x1, y1) = n1.coordinates.unwrap();
                    let (x2, y2) = n2.coordinates.unwrap();

                    // Now it's safe to get a mutable ref to the node!
                    let node = graph.get_mut(node_index).unwrap();
                    // If x1 < x2, then n1 is the "left" node and n2 is the "lower" node
                    if x1 < x2 {
                        // Take the lower x and left y
                        node.coordinates = Some((x2, y1));
                    } else {
                        // Otherwise, n1 is the "lower" node and n2 is the "left" node
                        // Take the lower x and left y
                        node.coordinates = Some((x1, y2));
                    }
                }
            }
        }

        // println!("Done filling {}/{} nodes! ({})", num_nodes_filled, num_nodes_to_fill, num_nodes_filled / num_nodes_to_fill);

        if !empty_node_found {
            break;
        }
    }
}

fn translate_grid(graph: &mut [Node], translation: (isize, isize)) {
    for node_index in 0..graph.len() {
        let node = graph.get_mut(node_index).expect("Sorry!");
        node.coordinates = node
            .coordinates
            .map(|(x, y)| (x + translation.0, y + translation.1))
    }
}

fn get_node_coordinates(graph: &mut [Node], id: &LightID) -> anyhow::Result<LightCoordinate> {
    graph
        .get(*id - 1)
        .context(format!("Invalid light ID: {}", id))
        .map(|t| t.coordinates.unwrap())
}

fn place_grid(graph: &mut [Node], orientation_info: Vec<LightPlacement>) -> anyhow::Result<()> {
    let (id1, (x1, y1)) = orientation_info
        .first()
        .context("Missing placement info.")?;
    let (id2, (x2, y2)) = orientation_info.get(1).context("Missing placement info.")?;
    // let (id3, (x3, y3)) = orientation_info.get(2).context("Missing placement info.")?;

    let base_node = graph
        .get(*id1 - 1)
        .context(format!("Invalid light ID: {}", id1))?;
    let (base_x, base_y) = base_node
        .coordinates
        .context("Graph should have arbitrary coordinates assigned before placement.")?;

    // Translate the base node to the origin
    translate_grid(graph, (-base_x, -base_y));

    // Apply some unitary linear transformation.
    // Or if we aren't being pretentious, maybe rotate/reflect the grid
    let (x2_initial, y2_initial) = get_node_coordinates(graph, id2)?;
    // println!("Graph: {:?}", graph);
    // println!("id1: {}", id2);
    // println!("Second point coordinates: ({}, {})", x2_initial, y2_initial);
    // let (x3_initial, y3_initial) = get_node_coordinates(graph, id1)?;

    // If we weren't using isize types, I would just hit this with the good ol change of basis
    // sledgehammer.
    //
    // However, we know a lot more - this is unitary, and is even in D_8
    // Maybe we just get one of the nodes in the right place?
    // But once we do this, there's nothing else to do, right? In full generality, sure,
    // we would need all light IDs, but this grid is axis-aligned.
    // Moreover, the reference points are interior, non-diagonal, points.
    let (x2_target, y2_target) = (*x2 - *x1, *y2 - *y1);
    // Non-diagonal = "we can tell x from y from their absolute values"
    let should_interchange = x2_initial.abs() != x2_target.abs();
    let x_scalar = if !should_interchange {
        x2_target / x2_initial
    } else {
        x2_target / y2_initial
    };
    let y_scalar = if !should_interchange {
        y2_target / y2_initial
    } else {
        y2_target / x2_initial
    };

    // Apply our rotation/reflection!
    for node_index in 0..graph.len() {
        let node = graph.get_mut(node_index).expect("Sorry!");
        node.coordinates = node.coordinates.map(|(x, y)| {
            if should_interchange {
                (y * x_scalar, x * y_scalar)
            } else {
                (x * x_scalar, y * y_scalar)
            }
        })
    }

    // Translate the base node to its target position (pulling the rest of the grid along with it!)
    translate_grid(graph, (*x1, *y1));
    Ok(())
}

fn solve(input: String, parameters: Parameters) -> anyhow::Result<OutputType> {
    let parsed = parse_input(&input[..], &parameters.part)?;
    let mut graph = parsed.0;

    match parameters.part {
        // In part 1, we need to find the ID of the center light
        ProblemPart::One => {
            mark_edge_distances(&mut graph);

            // We can do something more clever with a max_by, but for sake of my melted brain, I'm going
            // to just iterate over the collection and keep track of the max.
            // Just trust me :sob:
            let mut max = graph.first().unwrap().edge_distance.unwrap();
            let mut max_index: usize = 0;
            // Skip the first!
            for node_index in 1..graph.len() {
                let candidate = graph.get(node_index).unwrap().edge_distance.unwrap();
                if candidate > max {
                    max = candidate;
                    max_index = node_index;
                }
            }

            // Return the name of the node, not its index.
            Ok(OutputType::ID(max_index + 1))
        }
        // In part 2, we need to return the coordinates of a target light given orientation info
        ProblemPart::Two => {
            let (light_placements, target_id) = parsed.1.unwrap();
            // println!("Assigning arbitrary coordinates.");
            assign_arbitrary_coordinates(&mut graph);
            // println!("Graph after marking coordinates:");
            // for node_index in 0..graph.len() {
            //     println!("{}: {:?}", node_index + 1, graph.get(node_index).unwrap());
            // }
            place_grid(&mut graph, light_placements)?;
            // println!("Graph after correcting placement:");
            // for node_index in 0..graph.len() {
            //     println!("{}: {:?}", node_index + 1, graph.get(node_index).unwrap());
            // }

            let (x, y) = graph
                .get(target_id - 1)
                .context("Invalid target ID")?
                .coordinates
                .context("Missing coordinates!")?;
            Ok(Coordinate(x, y))
            // bail!("Unimplemented!")
            //Ok(Coordinate(12, 22))
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum OutputType {
    ID(usize),
    Coordinate(isize, isize),
}

create_problem_boilerplate!(6);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day_6::OutputType::{Coordinate, ID};
    use crate::io_util::tests::get_examples;

    fn test_p6_examples<P: ProblemParameters, S: ProblemSolution<P, OutputType>>(
        part: ProblemPart,
    ) {
        let filename = &format!("resources/day_{}/part {} examples.txt", P::get_day(), part);
        let examples = get_examples(filename, |x| {
            let mut output_parts = x.split(",");
            let first_part = output_parts
                .next()
                .map(|inner| str::parse(inner).expect("Example output must start with a number."))
                .expect("Example output must have at least one part.");

            // If the example has a second part, then it's a Coordinate output. Otherwise, it's just an ID.
            if let Some(second_part) = output_parts.next() {
                let second_part =
                    str::parse(second_part).expect("Second part of output must be a number.");
                Coordinate(first_part, second_part)
            } else {
                ID(first_part.try_into().unwrap())
            }
        });
        for (input, output) in examples {
            assert_eq!(S::solve(input, P::from_part(part.clone())).unwrap(), output);
        }
    }

    #[test]
    fn pt1_examples() {
        test_p6_examples::<Parameters, Solution>(ProblemPart::One);
    }
    #[test]
    fn pt2_examples() {
        test_p6_examples::<Parameters, Solution>(ProblemPart::Two);
    }
}
