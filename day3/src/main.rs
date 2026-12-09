use std::collections::HashSet;
use std::fs;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct HashPosition {
    row: isize,
    col: isize,
}

fn read_file_input(file_path: &str) -> Vec<Vec<char>> {
    let contents = fs::read_to_string(file_path).expect("Failed to read file");
    contents
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn part1_number_of_squares(map: &[Vec<char>]) -> usize {
    let mut count = 0;

    for (r, row) in map.iter().enumerate() {
        for (c, &top_left) in row.iter().enumerate() {
            if top_left != '#' {
                continue;
            }

            for (second_c, &top_right) in row.iter().enumerate().skip(c + 1) {
                let difference = second_c - c;
                let Some(bottom_row) = map.get(r + difference) else {
                    break;
                };

                let bottom_left = bottom_row.get(c);
                let bottom_right = bottom_row.get(second_c);
                if top_right == '#' && bottom_left == Some(&'#') && bottom_right == Some(&'#') {
                    count += 1;
                }
            }
        }
    }

    count
}
fn part2_rotated_number_of_squares(map: &[Vec<char>]) -> usize {
    let mut hash_coords = HashSet::new();
    for (r, row) in map.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == '#' {
                hash_coords.insert(HashPosition {
                    row: r as isize,
                    col: c as isize,
                });
            }
        }
    }

    let mut matching_sides = 0;
    for &a in &hash_coords {
        for &b in &hash_coords {
            if a == b {
                continue;
            }

            let dr = b.row - a.row;
            let dc = b.col - a.col;

            // Rotate the side by 90 degrees to find the opposite corners.
            let rotated_dr = dc;
            let rotated_dc = -dr;
            let opposite_a = HashPosition {
                row: a.row + rotated_dr,
                col: a.col + rotated_dc,
            };
            let opposite_b = HashPosition {
                row: b.row + rotated_dr,
                col: b.col + rotated_dc,
            };

            if hash_coords.contains(&opposite_a) && hash_coords.contains(&opposite_b) {
                matching_sides += 1;
            }
        }
    }

    // Each square is found once per side when traversed in the same direction.
    matching_sides / 4
}

fn main() {
    let map = read_file_input("puzzle.txt");

    let c1 = part1_number_of_squares(&map);
    println!("{}", c1);

    let c2 = part2_rotated_number_of_squares(&map);
    println!("{}", c2);
}

#[cfg(test)]
mod tests;
