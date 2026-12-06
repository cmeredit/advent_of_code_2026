use std::sync::Arc;
use anyhow::bail;
use crate::{problem, ProblemPart};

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
    neighbors: Vec<usize>
}

impl Node {
    fn new() -> Node {
        Node {
            edge_distance: None,
            neighbors: vec![],
        }
    }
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