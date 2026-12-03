use super::part1_robot_travels;
use super::read_file_input_and_convert_to_string;


const FINAL_ANSWER: usize = 16;

#[test]
fn test(){
    let waypoints = read_file_input_and_convert_to_string("tests.txt");

    assert_eq!(part1_robot_travels(waypoints.clone()), FINAL_ANSWER);
}