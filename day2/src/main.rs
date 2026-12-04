use std::fs;
use std::collections::HashMap;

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

fn get_furthest_colour_from_waypoint(current: char, available_colours: String) -> char {
    let current_pos = ROAD.find(current).unwrap();
    let mut target_pos = current_pos;
    let mut corresponding_letter = ROAD.chars().nth(target_pos).unwrap();

    while available_colours.find(corresponding_letter).is_none() {
        target_pos = (target_pos + ROAD.len() - 1) % ROAD.len();
        corresponding_letter = ROAD.chars().nth(target_pos).unwrap();
    }

    corresponding_letter
}

fn part2_robot_longest_distance_travelled(waypoints: String) -> usize {
    let mut w_count: HashMap<char, usize> = HashMap::new();

    for letter in waypoints.chars(){
        if w_count.get(&letter).is_none(){
            w_count.insert(letter, 1);
        }
        else {
            let count = w_count.get_mut(&letter).unwrap();
            *count += 1;
        }
    }

    let mut total = 0;
    total += 6 * w_count.get(&'r').copied().unwrap_or(0);
    w_count.remove(&'r');
    let mut current_letter = 'r';

    while !w_count.is_empty(){
        let available_colours: String = w_count.keys().copied().collect();
        let previous_pos = ROAD.find(current_letter).unwrap();
        current_letter = get_furthest_colour_from_waypoint(current_letter, available_colours);
        let current_pos = ROAD.find(current_letter).unwrap();
        let distance = if current_pos < previous_pos {
            ROAD.len() - previous_pos + current_pos
        } else if current_pos == previous_pos {
            ROAD.len()
        } else {
            current_pos - previous_pos
        };
        let count = *w_count.get(&current_letter).unwrap();
        total += distance + (count - 1) * ROAD.len();
        w_count.remove(&current_letter);
    }

    total
}



fn main() {
    // load in the input:
    let waypoints = read_file_input_and_convert_to_string("puzzle.txt");


    println!("{}", part1_robot_travels(waypoints.clone()));

    println!("{} ", part2_robot_longest_distance_travelled(waypoints.clone()));
    
}


#[cfg(test)]
mod tests;