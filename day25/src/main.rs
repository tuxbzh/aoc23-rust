use std::collections::{HashMap, HashSet};

use pathfinding::directed::dijkstra::dijkstra;
use rand::{thread_rng, Rng};

#[derive(Debug, Clone)]
struct Puzzle {
    nodes: HashSet<String>,
    edges: Vec<(String, String)>,
}

fn parse(input: &str) -> Puzzle {
    let mut nodes = HashSet::new();
    let mut edges = Vec::new();

    for l in input.lines() {
        let (left, right) = l.split_once(':').unwrap();
        let left_node = left.to_owned();
        nodes.insert(left_node.clone());

        let sp = right.split_whitespace();
        for rn in sp {
            let right_node = rn.to_owned();
            nodes.insert(right_node.clone());
            edges.push((left_node.clone(), right_node.clone()));
            edges.push((right_node, left_node.clone()));
        }
    }

    Puzzle { nodes, edges }
}

fn find_path(puzzle: &Puzzle, start: &String, end: &String) -> Option<Vec<String>> {
    let res = dijkstra(
        start,
        |node| {
            let n = node.clone();
            puzzle
                .edges
                .iter()
                .filter_map(move |(l, r)| (*l == n).then_some((r.to_owned(), 1)))
        },
        |node| node == end,
    );

    res.map(|(r, _)| r)
}

fn count_nodes_help(puzzle: &Puzzle, current: &String, visited: &mut HashSet<String>) {
    if !visited.insert(current.clone()) {
        return;
    }
    puzzle
        .edges
        .iter()
        .filter(|(l, _)| l == current)
        .for_each(|(_, r)| count_nodes_help(puzzle, r, visited));
}

fn count_nodes(puzzle: &Puzzle, start: &String) -> usize {
    let mut visited = HashSet::new();
    count_nodes_help(puzzle, start, &mut visited);
    visited.len()
}

fn part1(puzzle: &Puzzle) -> usize {
    // Find edges to remove
    let mut rng = thread_rng();
    let nodes_list = puzzle.nodes.iter().collect::<Vec<_>>();
    let mut edges_count: HashMap<(String, String), u32> = HashMap::new();

    for _ in 0..250 {
        let n = rng.gen_range(0..puzzle.nodes.len());
        let m = rng.gen_range(0..puzzle.nodes.len());
        let node1 = nodes_list[n];
        let node2 = nodes_list[m];
        let path = find_path(puzzle, node1, node2).unwrap();

        for w in path.windows(2) {
            *edges_count.entry((w[0].clone(), w[1].clone())).or_insert(0) += 1;
            *edges_count.entry((w[1].clone(), w[0].clone())).or_insert(0) += 1;
        }
    }

    let mut edges_count_list = edges_count.into_iter().collect::<Vec<_>>();
    edges_count_list.sort_unstable_by(|(_, a), (_, b)| b.cmp(a));

    // Removes the edges
    let mut new_puzzle = puzzle.clone();
    let mut edges_node = Vec::new();

    for (edge, _) in edges_count_list.into_iter().take(6) {
        new_puzzle.edges.retain(|e| e != &edge);
        if !edges_node.contains(&edge.0) {
            edges_node.push(edge.0);
        }
    }

    // Count nodes
    let c1 = count_nodes(&new_puzzle, &edges_node[0]);
    let c2 = count_nodes(&new_puzzle, &edges_node[1]);

    c1 * c2
}

fn main() {
    let puzzle = parse(include_str!("../input"));
    println!("Part 1 = {}", part1(&puzzle));
}
