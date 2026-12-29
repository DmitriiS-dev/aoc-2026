use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;
use std::collections::VecDeque;
use std::cmp::{min, max};
use std::collections::BinaryHeap;
use std::cmp::Reverse;


#[derive(Eq, Hash, PartialEq, Clone, PartialOrd, Ord)]
struct Positions{
    row: usize,
    col: usize,
}


fn read_file_input(filename: &str) -> Vec<Vec<Vec<char>>> {
    let file = File::open(filename).expect("Unable to open file");
    let reader = BufReader::new(file);
    let mut content: Vec<Vec<Vec<char>>> = Vec::new();
    let mut grid: Vec<Vec<char>> = Vec::new();

    let mut shelter_id: u8 = 0;

    for line in reader.lines() {
        let line = line.expect("Unable to read line");
        if line.trim().is_empty(){
            content.push(grid);
            grid = Vec::new();
            shelter_id = 0;
        }
        else{
            if line.contains('S'){
                let mut new_line = Vec::new();
                for c in line.chars() {
                    if c == 'S' {
                        assert!(shelter_id < 26, "more than 26 shelters in one grid");
                        new_line.push((b'a' + shelter_id) as char);
                        shelter_id += 1;
                    } else {
                        new_line.push(c);
                    }
                }
                grid.push(new_line);
            }
            else{
                grid.push(line.chars().collect());
            }
        }
    }
    content.push(grid);
    content
}


// PART 1 LOGIC:
fn robot_walker(grid: &Vec<Vec<char>>, row: usize, col: usize) -> HashMap<char, i32> {

    let mut dist: Vec<Vec<Option<i32>>> = grid.iter().map(|r| vec![None; r.len()]).collect();
    let mut distance_to_shel: HashMap<char, i32> = HashMap::new();

    let mut queue: VecDeque<Positions> = VecDeque::new();
    dist[row][col] = Some(0);
    queue.push_back(Positions { row, col });


    while let Some(Positions { row, col }) = queue.pop_front(){
        let current_dist = dist[row][col].unwrap();

        let c = grid[row][col];
        if c.is_ascii_lowercase() {
            distance_to_shel.insert(c, current_dist);
        }

        let mut neighbours: Vec<Positions> = Vec::new();
        if row > 0 {
            neighbours.push(Positions { row: row - 1, col });
        }
        if row < grid.len() - 1 {
            neighbours.push(Positions { row: row + 1, col });
        }
        if col > 0 {
            neighbours.push(Positions { row, col: col - 1 });
        }
        if col < grid[row].len() - 1 {
            neighbours.push(Positions { row, col: col + 1 });
        }


        for neighbour in neighbours {
            if grid[neighbour.row][neighbour.col] != '#' && dist[neighbour.row][neighbour.col].is_none() {
                dist[neighbour.row][neighbour.col] = Some(current_dist + 1);
                queue.push_back(neighbour);
            }
        }
    }

    distance_to_shel
}

fn total_robot_moves(grid: &Vec<Vec<char>>) -> u64 {
    let mut total_per_grid = 0;

    let mut distance_to_shel_per_robot: Vec<HashMap<char, i32>> = Vec::new();

    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            if grid[row][col] == '@' {
                //begin flood fill
                distance_to_shel_per_robot.push(robot_walker(grid, row, col));
            }
        }
    }
    
    for (i, robot) in distance_to_shel_per_robot.iter().enumerate() {
        for (key,val) in robot {
            total_per_grid += *val as u64;
            // println!("Robot {}: Shelter {} at distance {}", i, key, val);

        }
    }

    total_per_grid
}


fn part1(input: &Vec<Vec<Vec<char>>>) -> u64 {
    let mut total = 1 as u64;
    for grid in input {
        total *= total_robot_moves(grid);
    }
    total
}
// PART 1 LOGIC END:



// PART 2 LOGIC:

// find shelters and compute the distance from shelter at each position grid (painted tiles)
fn painted_tiles_from_shelter(grid: &Vec<Vec<char>>) -> Vec<Vec<usize>> {
    let mut distance_grid: Vec<Vec<usize>> = vec![vec![usize::MAX; grid[0].len()]; grid.len()];

    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            if grid[row][col].is_ascii_lowercase() {
                distance_grid[row][col] = 0;
                // flood fill:
                let mut queue: VecDeque<(usize, usize)> = VecDeque::new();

                queue.push_back((row, col));
                while let Some((r, c)) = queue.pop_front() {
                    let current_dist = distance_grid[r][c];
                    let neighbours = [
                        (r.wrapping_sub(1), c), // wrapping_sub -> handles underflow for usize
                        (r + 1, c),
                        (r, c.wrapping_sub(1)),
                        (r, c + 1),
                    ];
                    for &(nr, nc) in &neighbours {
                        if nr >= grid.len() || nc >= grid[0].len() {
                            continue; // off the grid, skip
                        }
                        else if grid[nr][nc] != '#' && distance_grid[nr][nc] > current_dist + 1 {
                            distance_grid[nr][nc] = current_dist + 1;
                            queue.push_back((nr, nc));
                        }
                    }
                }
            }
        }
    }

    // debug distance grid print
    // for row in 0..distance_grid.len() {
    //     for col in 0..distance_grid[row].len() {
    //         println!("{}", distance_grid[row][col]);
    //     }
    // }

    distance_grid
}

// grid as input and direction - snapshot for each robot as output
fn compute_snapshot(grid: &Vec<Vec<char>>, current_robot_positions: &Vec<Positions>, direction: (i32,i32)) -> Vec<Positions>{
    // compute the other 4 snapshots (move L,R,U,D) and check if we have seen them before pushing to the queue
    let mut new_snapshot: Vec<Positions> = Vec::<Positions>::new();
    for robot in current_robot_positions {
        let row = robot.row as i32;
        let col = robot.col as i32;
        let neighbours: [(i32,i32); 4] = [
            (row - 1, col),
            (row + 1, col),
            (row, col - 1),
            (row, col + 1),
        ];
        let (dr, dc) = direction;
        let new_row = row + dr;
        let new_col = col + dc;
        if new_row >= 0 && new_row < grid.len() as i32 && new_col >= 0 && new_col < grid[0].len() as i32 && grid[new_row as usize][new_col as usize] != '#' {
            // valid move, update robot position
            let mut new_robot = Positions { row: new_row as usize, col: new_col as usize };
            new_snapshot.push(new_robot);
        }
        else{
            new_snapshot.push(Positions { row: robot.row, col: robot.col });
        }
    }
    new_snapshot

}

fn total_robot_moves_part2(grid: &Vec<Vec<char>>) -> u64 {
    let distance_grid = painted_tiles_from_shelter(grid);

    // create a visited snapshot hashmap
    let mut visited_snapshots: HashMap<Vec<Positions>, bool> = HashMap::new();

    // score, presses, snapshot
    let mut priority_queue: BinaryHeap<Reverse<(usize,usize, Vec<Positions>)>> = BinaryHeap::new(); // number of pressess + furthest distance from shelter

    let number_of_presses = 0;
    let mut current_snapshot = Vec::<Positions>::new();
    // compute the first snapshot (distance from shelters for each robot + number of presses)
    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            if grid[row][col] == '@' {
                current_snapshot.push(Positions { row, col });
            }
        }
    }
    priority_queue.push(Reverse((0, number_of_presses, current_snapshot.clone())));
    visited_snapshots.insert(current_snapshot.clone(), true);

    while let Some(Reverse((_, current_presses, current_snapshot))) = priority_queue.pop() {
        let mut total_distances_from_shelters = 0;
        for robot in &current_snapshot {
            let row = robot.row;
            let col = robot.col;
            total_distances_from_shelters += distance_grid[row][col];
        }
        // compute new snapshot:
        let neighbours: [(i32,i32); 4] = [            
            (0 - 1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
        ];
        for &(nr, nc) in &neighbours {
            let new_snapshot = compute_snapshot(&grid, &current_snapshot, (nr,nc));
            if !visited_snapshots.contains_key(&new_snapshot) {
                visited_snapshots.insert(new_snapshot.clone(), true);
                let furthest_robot = new_snapshot.iter().map(|robot| distance_grid[robot.row][robot.col]).max().unwrap_or(0);
                priority_queue.push(Reverse((furthest_robot+current_presses + 1, current_presses + 1, new_snapshot)));
            }
        }
        // while all of the robots dont have a distanace form shelter of 0
        if total_distances_from_shelters == 0 {
            return current_presses as u64;
        }
    }

    panic!("No solution found");
}


fn part2(input: &Vec<Vec<Vec<char>>>) -> u64 {

    let mut total = 1 as u64;
    for grid in input{
        total *= total_robot_moves_part2(grid);
    }
    total
    
}


fn main() {

    let input = read_file_input("puzzle.txt");

    let part1 = part1(&input);
    println!("Part 1: {}", part1);


    let part2 = part2(&input);
    println!("Part 2: {}", part2);
}   
