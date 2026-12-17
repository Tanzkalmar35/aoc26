use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    fs::File,
    io::{self, BufRead},
    vec,
};

pub type Pos = (usize, usize);

const WALL: char = '#';

pub fn run() -> usize {
    let mazes = parse_input("./src/day10/input.txt");
    let mut res = 1;

    for maze in mazes {
        res = res * solve_astar(maze)
    }

    res
}

pub fn parse_input(path: &str) -> Vec<Vec<Vec<char>>> {
    let lines = io::BufReader::new(File::open(path).unwrap()).lines();
    let mut res = vec![];
    let mut maze: Vec<Vec<char>> = vec![];

    for line in lines.map_while(Result::ok) {
        if line.is_empty() {
            res.push(maze.clone());
            maze.clear();
        } else {
            maze.push(line.chars().collect());
        }
    }

    res
}

fn solve_astar(maze: Vec<Vec<char>>) -> usize {
    let mut starts = vec![];
    let mut ends = vec![];

    for (x, row) in maze.iter().enumerate() {
        for (y, _) in row.iter().enumerate() {
            let pos = (x, y);
            if maze[x][y] == '@' {
                if starts.contains(&pos) {
                    continue;
                } else {
                    starts.push(pos);
                }
            } else if maze[x][y] == 'S' {
                if ends.contains(&pos) {
                    continue;
                } else {
                    ends.push(pos);
                }
            }
        }
    }

    let mut res = 0;
    let mut tmp = 0;

    for start in &starts {
        for end in &ends {
            if let Some(path) = astar(start.clone(), end.clone(), &maze) {
                if tmp == 0 {
                    tmp = path.len() - 1;
                } else if path.len() - 1 < tmp {
                    tmp = path.len() - 1;
                }
            }
        }

        res = res + tmp;
        tmp = 0;
    }

    res
}

/// Finds a shortest path from `start` to `end` using A* with 4-way movement.
///
/// Returns the path including both endpoints, or `None` if there is no path
/// or either endpoint is out of bounds or a wall. Rows may differ in length.
pub fn astar(start: Pos, end: Pos, maze: &Vec<Vec<char>>) -> Option<Vec<Pos>> {
    let open = |(r, c): Pos| {
        maze.get(r)
            .and_then(|row| row.get(c))
            .is_some_and(|&ch| ch != WALL)
    };
    if !open(start) || !open(end) {
        return None;
    }

    // Manhattan distance never overestimates on a 4-way grid with unit steps.
    let h = |(r, c): Pos| r.abs_diff(end.0) + c.abs_diff(end.1);

    let mut g: Vec<Vec<usize>> = maze.iter().map(|row| vec![usize::MAX; row.len()]).collect();
    let mut parent: Vec<Vec<Option<Pos>>> = maze.iter().map(|row| vec![None; row.len()]).collect();

    // Min-heap of (f, h, g, position). Ties on f favor cells nearer the goal.
    let mut heap = BinaryHeap::new();
    g[start.0][start.1] = 0;
    heap.push(Reverse((h(start), h(start), 0, start)));

    while let Some(Reverse((_, _, cost, pos))) = heap.pop() {
        if pos == end {
            let mut path = vec![end];
            let mut current = end;
            while let Some(prev) = parent[current.0][current.1] {
                path.push(prev);
                current = prev;
            }
            path.reverse();
            return Some(path);
        }

        // Skip stale entries left behind when a cheaper route was found.
        if cost > g[pos.0][pos.1] {
            continue;
        }

        let (r, c) = pos;
        // wrapping_sub turns -1 into a huge index, which `open` rejects.
        let neighbors = [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ];

        for next in neighbors {
            if !open(next) {
                continue;
            }
            let next_cost = cost + 1;
            if next_cost < g[next.0][next.1] {
                g[next.0][next.1] = next_cost;
                parent[next.0][next.1] = Some(pos);
                let est = h(next);
                heap.push(Reverse((next_cost + est, est, next_cost, next)));
            }
        }
    }

    None
}
