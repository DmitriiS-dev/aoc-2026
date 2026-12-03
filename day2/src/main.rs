use std::fs;

const ROAD: &str = "roygbv";

fn read_file_input_and_convert_to_string(file_path: &str) -> String {
    let contents = fs::read_to_string(file_path).expect("Failed to read file");

    contents
}

fn part1_robot_travels(waypoints: String) -> usize {

    let mut total = 0;
    let mut current_pos = 0;
    let road_length = ROAD.len();

    for target_letter in waypoints.chars() {

        let letter_index = ROAD.find(target_letter).unwrap();

        if letter_index < current_pos {
            total += road_length - current_pos+ letter_index;
            
        }
        else if letter_index == current_pos {
            total += road_length;
        }
        else{
            total += letter_index - current_pos;
        }
        current_pos = letter_index;
    
    }

    total
    
}



fn main() {
    // load in the input:
    let waypoints = read_file_input_and_convert_to_string("puzzle.txt");


    println!("{}", part1_robot_travels(waypoints.clone()));
    
}


#[cfg(test)]
mod tests;