use super::{read_file_input, part1};

#[test]
fn test_part1(){
    let test_input = read_file_input("test.txt");

    assert_eq!(part1(test_input.clone()), 16);
}