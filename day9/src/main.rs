use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::VecDeque;


struct Tile {
    row: usize,
    col: usize,
    possible_vals: Vec<char>
}


fn read_file_input(file_path: &str) -> Vec<Vec<char>> {
    let file = File::open(file_path).expect("Error reading a file");
    let reader = BufReader::new(file);

    let mut result = Vec::new();

    for line in reader.lines(){
        let line = line.expect("Error reading a line");
        let chars: Vec<char> = line.chars().collect();
        result.push(chars);
    }

    result
}

fn get_neighbour(grid: &Vec<Vec<char>>, row: usize, col: usize, (dr, dc): (isize, isize)) -> Option<char>{

    // checked_add_signed returns None if below zero (out of bounds for top and left)
    let r = row.checked_add_signed(dr)?;
    let c = col.checked_add_signed(dc)?;

    // returns None if you are out of bounds for bottom and right
    grid.get(r)?.get(c).copied()

}

fn get_possible_vals(grid: &Vec<Vec<char>>, row: usize, col: usize) -> Vec<char> {
    if grid[row][col] != '.' {
        return vec![grid[row][col]];
    }

    // Some(true)  = it connects to me
    // Some(false) = it doesn't connect to me
    // None        = don't know yet
    let up = match get_neighbour(grid, row, col, (-1, 0)) {
        Some('.') => None,
        Some('|' | 'F' | '7') => Some(true),
        _ => Some(false),
    };
    let down = match get_neighbour(grid, row, col, (1, 0)) {
        Some('.') => None,
        Some('|' | 'L' | 'J') => Some(true),
        _ => Some(false),
    };
    let left = match get_neighbour(grid, row, col, (0, -1)) {
        Some('.') => None,
        Some('-' | 'F' | 'L') => Some(true),
        _ => Some(false),
    };
    let right = match get_neighbour(grid, row, col, (0, 1)) {
        Some('.') => None,
        Some('-' | '7' | 'J') => Some(true),
        _ => Some(false),
    };

    // which sides each shape uses: up, down, left, right
    let shapes = [
        ('|', true, true, false, false),
        ('-', false, false, true, true),
        ('F', false, true, false, true),
        ('7', false, true, true, false),
        ('L', true, false, false, true),
        ('J', true, false, true, false),
    ];

    let mut vals = Vec::new();

    for (shape, u, d, l, r) in shapes {
        if (up == None || up == Some(u))
            && (down == None || down == Some(d))
            && (left == None || left == Some(l))
            && (right == None || right == Some(r))
        {
            vals.push(shape);
        }
    }

    vals
}


fn part1(mut grid: Vec<Vec<char>>) -> usize {

    let mut queue = VecDeque::new();

    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            queue.push_back(Tile {
                row: row,
                col: col,
                possible_vals: get_possible_vals(&grid, row, col),
            })

        }
    }

    let mut stuck = 0;

    while let Some(mut tile) = queue.pop_front(){
        if tile.possible_vals.len() > 1{
            tile.possible_vals = get_possible_vals(&grid, tile.row, tile.col);
        }

        if tile.possible_vals.len() == 1 {
            grid[tile.row][tile.col] = tile.possible_vals[0];
            stuck = 0;
        } else {
            queue.push_back(tile);
            stuck += 1;
            if stuck >= queue.len() {
                break;
            }
        }
    }


    let mut total = 0;


    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            let base = match grid[row][col] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            total += base * (1 + row + 1000 * col);
        }
    }

    total


}


fn main() {

    let input = read_file_input("puzzle.txt");
    println!("{:?}", input);

    println!("{}", part1(input));

}
