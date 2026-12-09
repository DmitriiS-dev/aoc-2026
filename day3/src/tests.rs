use super::{part1_number_of_squares, part2_rotated_number_of_squares, read_file_input};

#[test]
fn test_part1() {
    let map = read_file_input("test.txt");
    let map1 = read_file_input("test1.txt");
    let map2 = read_file_input("test2.txt");
    let map3 = read_file_input("test3.txt");

    assert_eq!(part1_number_of_squares(&map), 30);
    assert_eq!(part1_number_of_squares(&map1), 5);
    assert_eq!(part1_number_of_squares(&map2), 2);
    assert_eq!(part1_number_of_squares(&map3), 1);
}

#[test]
fn test_part2() {
    let map = read_file_input("test_part2.txt");
    assert_eq!(part2_rotated_number_of_squares(&map), 1);
}
