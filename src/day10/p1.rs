use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufRead},
    rc::Rc,
    vec,
};

#[derive(Clone, Debug, PartialEq)]
struct MazeNode {
    x: usize,
    y: usize,
    parent: Option<Rc<MazeNode>>,
}

pub fn run() -> usize {
    let mazes = parse_input("./src/day10/input.txt");
    let mut res = 1;

    for maze in mazes {
        res = res * solve(maze)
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

fn solve(maze: Vec<Vec<char>>) -> usize {
    let starting_points = find_starting_points(&maze);
    let mut res = 0;

    for (start_x, start_y) in starting_points {
        // BFS
        let mut frontier: VecDeque<Rc<MazeNode>> = VecDeque::new();
        let mut found_shelter: Option<Rc<MazeNode>> = None;

        let starting_node = Rc::new(MazeNode {
            x: start_x,
            y: start_y,
            parent: None,
        });
        frontier.push_back(Rc::clone(&starting_node));

        while found_shelter.is_none() {
            if frontier.is_empty() {
                panic!("No solution found!")
            }

            let node = frontier.pop_front().unwrap();

            // Right next
            let right_node = Rc::new(MazeNode {
                x: node.x + 1,
                y: node.y,
                parent: Some(Rc::clone(&node)),
            });
            let right = maze[right_node.x][right_node.y];
            if right == '.' {
                frontier.push_back(right_node)
            } else if right == 'S' {
                found_shelter = Some(right_node);
                break;
            }

            // Left next
            let left_node = Rc::new(MazeNode {
                x: node.x - 1,
                y: node.y,
                parent: Some(Rc::clone(&node)),
            });
            let right = maze[left_node.x][left_node.y];
            if right == '.' {
                frontier.push_back(left_node)
            } else if right == 'S' {
                found_shelter = Some(left_node);
                break;
            }

            // Top next
            let top_node = Rc::new(MazeNode {
                x: node.x,
                y: node.y + 1,
                parent: Some(Rc::clone(&node)),
            });
            let right = maze[top_node.x][top_node.y];
            if right == '.' {
                frontier.push_back(top_node)
            } else if right == 'S' {
                found_shelter = Some(top_node);
                break;
            }

            // Bottom next
            let bottom_node = Rc::new(MazeNode {
                x: node.x,
                y: node.y - 1,
                parent: Some(Rc::clone(&node)),
            });
            let right = maze[bottom_node.x][bottom_node.y];
            if right == '.' {
                frontier.push_back(bottom_node)
            } else if right == 'S' {
                found_shelter = Some(bottom_node);
                break;
            }
        }

        let opt_path = backtrace(&starting_node, found_shelter.as_ref().unwrap());
        res = res + opt_path.len();
    }

    println!("{res}");

    res
}

fn find_starting_points(maze: &Vec<Vec<char>>) -> Vec<(usize, usize)> {
    let mut res = vec![];

    for (i, row) in maze.iter().enumerate() {
        for (j, _) in row.iter().enumerate() {
            if maze[i][j] == '@' {
                if res.contains(&(i, j)) {
                    continue;
                } else {
                    res.push((i, j));
                }
            }
        }
    }

    res
}

fn backtrace(start: &Rc<MazeNode>, end: &Rc<MazeNode>) -> Vec<Rc<MazeNode>> {
    let mut path = vec![];
    let mut current = Some(Rc::clone(end));

    while let Some(node) = current {
        if Rc::ptr_eq(&node, start) {
            break;
        }

        current = node.parent.clone();
        path.push(node);
    }

    path.reverse();
    path
}
