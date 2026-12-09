use::std::fs;
use::std::collections::HashSet;


#[derive(Debug, Hash, Eq, PartialEq, Clone, Ord, PartialOrd)]
struct HashPosition{
    row: isize,
    col: isize
}

#[derive(Debug, Hash, Eq, PartialEq)]
struct Square{
    corners: Vec<HashPosition>,
}

fn read_file_input(file_path: &str) -> Vec<Vec<char>>{
    let mut map: Vec<Vec<char>> =  Vec::new();
    let contents = fs::read_to_string(file_path).expect("Failed to read file");
    for line in contents.lines(){
        map.push(line.chars().collect());
    }
    map
}

fn part1_number_of_squares(map: Vec<Vec<char>>) -> usize{
    let mut count = 0;
    for r in 0..map.len(){
        for c in 0..map[r].len(){
            if map[r][c] == '#' {
                for second_c in (c+1)..map[r].len(){
                    if map[r][second_c] == '#'{
                        // possible square:
                        let difference = second_c-c;
                        if r + difference >= map.len() {
                            continue;
                        }
                        let bottom_left = map[r+difference][c];
                        let bottom_right = map[r+difference][second_c];
                        if bottom_left == '#' && bottom_right == '#' {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count
}
fn part2_rotated_number_of_squares(map: Vec<Vec<char>>) -> usize{
    let mut count = 0;
    let row_len = map.len() as isize;
    let col_len = map[0].len() as isize;

    // load all of the values into a hashset - struct

    let mut hash_coords = HashSet::new();
    let mut seen_squares = HashSet::new();
    let mut arr = Vec::new();

    for r in 0..row_len{
        for c in 0..col_len{
            if map[r as usize][c as usize] == '#'{
                hash_coords.insert(HashPosition{row: r as isize, col: c as isize});
                arr.push(HashPosition{row: r as isize, col: c as isize});
            }
        }
    }
    //compute the diagonal values (for entire line)
    for A in &hash_coords{
        for B in &hash_coords{
            if A == B {
                continue;
            }
            let dr = B.row - A.row;
            let dc = B.col - A.col;

            // clockwise rotation
            let rotated_dr = dc;
            let rotated_dc = -dr;

            let new_row1 = A.row + rotated_dr;
            let new_col1 = A.col + rotated_dc;

            let new_row2 = B.row + rotated_dr;
            let new_col2 = B.col + rotated_dc; 

            let mut corners = vec![
                A.clone(),
                B.clone(),
                HashPosition { row: new_row1, col: new_col1 },
                HashPosition { row: new_row2, col: new_col2 },
            ];
            corners.sort();
            let square = Square { corners };

            if hash_coords.contains(&HashPosition{row: new_row1, col: new_col1}) && hash_coords.contains(&HashPosition{row: new_row2, col: new_col2}) && !seen_squares.contains(&square){
                seen_squares.insert(square);
                count += 1;
            }
            
        }
    }

    count
}

fn main() {
    let map = read_file_input("puzzle.txt");

    let c1 = part1_number_of_squares(map.clone());
    println!("{}", c1);

    let c2 = part2_rotated_number_of_squares(map.clone());
    println!("{}", c2);
    
}


#[cfg(test)]
mod tests;