use crate::{ProblemPart, problem};
use anyhow::{Context, bail};

pub struct Parameters {}

fn from_part(part: ProblemPart) -> Parameters {
    Parameters {}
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
struct Node {
    edge_distance: Option<usize>,
    neighbors: Vec<usize>,
}

impl Node {
    fn new() -> Node {
        Node {
            edge_distance: None,
            neighbors: vec![],
        }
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
    let result = result.iter().max().map(|t| *t);
    result.context("Input has no max ID!")
}

// Given the input string, initializes all the nodes and hooks them together.
fn parse_input(input: &str) -> Vec<Node> {
    todo!()
}

fn mark_edge_distances(graph: Vec<Node>) -> Vec<Node> {
    todo!()
}

fn solve(input: String, parameters: Parameters) -> anyhow::Result<usize> {
    bail!("Not implemented yet!")
}

problem!(6);
