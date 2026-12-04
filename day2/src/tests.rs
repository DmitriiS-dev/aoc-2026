use super::part1_robot_travels;
use super::part2_robot_longest_distance_travelled;
use super::read_file_input_and_convert_to_string;


const FINAL_ANSWER: usize = 16;

#[test]
fn test(){
    let waypoints = read_file_input_and_convert_to_string("tests.txt");

    assert_eq!(part1_robot_travels(waypoints.clone()), FINAL_ANSWER);
}

#[test]
fn test_part2_examples() {
    assert_eq!(part2_robot_longest_distance_travelled("rybryb".into()), 32);
    assert_eq!(part2_robot_longest_distance_travelled("vrvbvg".into()), 33);
    assert_eq!(part2_robot_longest_distance_travelled("groovyyoyo".into()), 55);
    assert_eq!(
        part2_robot_longest_distance_travelled("roygbvroygbvroygbv".into()),
        103
    );
}