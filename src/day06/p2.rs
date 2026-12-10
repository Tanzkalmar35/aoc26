use std::collections::HashMap;

use crate::util::read_lines;

pub fn run() -> (i32, i32) {
    let lines = read_lines("./src/day06/input.txt").unwrap();

    let mut nodes: HashMap<usize, Vec<usize>> = HashMap::new();
    let _ = lines.map_while(Result::ok).for_each(|line| {
        let mut raw_node = line.split("-");
        let r = raw_node.next().unwrap();
        let mut conns: Vec<usize> = raw_node
            .next()
            .unwrap()
            .split(",")
            .map(|conn| conn.parse::<usize>().unwrap())
            .collect();
        let value = r.parse::<usize>().unwrap();

        nodes
            .entry(value)
            .and_modify(|v| {
                for conn in conns.clone() {
                    if !v.contains(&conn) {
                        v.extend_from_slice(&mut conns)
                    }
                }
            })
            .or_insert(conns.clone());

        for conn in conns {
            nodes
                .entry(conn)
                .and_modify(|v| {
                    v.push(value);
                })
                .or_insert(vec![value]);
        }
    });

    // Take only 2 corners
    let corner = nodes
        .iter()
        .find(|(_, v)| v.len() == 2)
        .map(|(k, _)| k)
        .unwrap();
    let mut first_frontier = vec![*corner];
    first_frontier.append(&mut expand_until_corner(corner, nodes.clone()));

    let nw = expand_frontier(first_frontier, nodes); // lvl -> [row]
    let (x1, y1) = map_to_coords(nw);

    (x1, y1)
}

fn expand_until_corner(node: &usize, nodes: HashMap<usize, Vec<usize>>) -> Vec<usize> {
    let mut visited_nodes: Vec<usize> = vec![];
    let mut next_node: Option<&usize> = Some(node);

    while let Some(next) = next_node {
        let adj_nodes = nodes.get(&next).unwrap();

        // As we're moving on border elements, each node should have 3 edges.
        // One is the previous one on the border, one is the next one on the border, and one is the
        // node to the middle. We only care about the next one on the border.
        for adj_node in adj_nodes {
            let edges_ahead = nodes.get(adj_node).unwrap();
            match edges_ahead.len() {
                0 | 1 => panic!("Invalid"),
                2 => {
                    // Corner
                    // In a 3x3 grid, the middle border finds both corners, the starting and target
                    // point.
                    if adj_node == node {
                        // Is starting point
                        continue;
                    }

                    // adj_node is the last before the next corner - finished
                    next_node = None;
                    visited_nodes.push(*adj_node);
                    break;
                }
                3 => {
                    // Middle border
                    if visited_nodes.contains(adj_node) {
                        continue;
                    }

                    next_node = Some(adj_node);
                    visited_nodes.push(*adj_node);
                    break;
                }
                4.. => continue,
            }
        }
    }

    visited_nodes
}

fn expand_frontier(
    start_frontier: Vec<usize>,
    nodes: HashMap<usize, Vec<usize>>,
) -> HashMap<usize, Vec<usize>> {
    let mut res = HashMap::new();
    let mut lvl = 1;
    let mut frontier = start_frontier.clone();
    res.insert(0, start_frontier.clone());

    loop {
        let mut new_frontier = vec![];
        for f in &frontier {
            let adj_nodes = nodes.get(&f).unwrap();
            for node in adj_nodes {
                if res.get(&(lvl - 1)).unwrap().contains(&node) {
                    continue;
                }
                if lvl >= 2 && res.get(&(lvl - 2)).unwrap().contains(&node) {
                    continue;
                }

                if frontier.contains(node) {
                    continue;
                }

                new_frontier.push(*node);
            }
        }

        res.insert(lvl, new_frontier.clone());
        if lvl < start_frontier.len() - 1 {
            lvl += 1;
            frontier = new_frontier;
        } else {
            break;
        }
    }

    res
}

fn map_to_coords(grid: HashMap<usize, Vec<usize>>) -> (i32, i32) {
    let mut x1: i32 = -1;
    let mut y1: i32 = -1;
    let mut x2: i32 = -1;
    let mut y2: i32 = -1;
    let mut x3: i32 = -1;
    let mut y3: i32 = -1;
    let mut x2026: i32 = -1;
    let mut y2026: i32 = -1;

    for (row, row_values) in grid {
        for (col, row_col_value) in row_values.iter().enumerate() {
            if row_col_value == &1 {
                x1 = col as i32;
                y1 = row as i32;
            } else if row_col_value == &2 {
                x2 = col as i32;
                y2 = row as i32;
            } else if row_col_value == &3 {
                x3 = col as i32;
                y3 = row as i32;
            } else if row_col_value == &2026 {
                x2026 = col as i32;
                y2026 = row as i32;
            }

            if x1 != -1 && x2 != -1 && x3 != -1 && x2026 != -1 {
                break;
            }
        }
    }

    let ux = x2 - x1;
    let uy = y2 - y1;
    let vx = x3 - x1;
    let vy = y3 - y1;
    let det = ux * vy - vx * uy;

    let u1 = 29 - 47;
    let v1 = 56 - 47;
    let a1 = (u1 * vy - v1 * uy) / det;
    let b1 = (v1 * ux - u1 * vx) / det;

    let u2 = 59 - 30;
    let v2 = 35 - 30;
    let a2 = (u2 * vy - v2 * uy) / det;
    let b2 = (v2 * ux - u2 * vx) / det;

    let res_x1 = 47 + a1 * (x2026 - x1) + b1 * (y2026 - y1);
    let res_y1 = 30 + a2 * (x2026 - x1) + b2 * (y2026 - y1);

    (res_x1, res_y1)
}
