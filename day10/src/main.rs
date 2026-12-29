use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;
use std::collections::VecDeque;
use std::cmp::min;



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
            println!("Robot {}: Shelter {} at distance {}", i, key, val);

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


fn part2(input: &Vec<Vec<Vec<char>>>) -> u64 {
    // 

    0
}


fn main() {

    let input = read_file_input("puzzle.txt");
    // for grid in &input {
    //     for row in grid {
    //         for cell in row {
    //             print!("{}", cell);
    //         }
    //         println!();
    //     }
    //     println!();
    // }

    let part1 = part1(&input);
    println!("Part 1: {}", part1);
}   
