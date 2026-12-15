use super::{read_file_input, part1};

#[test]
fn test(){
    let test_input = read_file("test.txt");

    assert_eq!(part1(test_input.clone()), 6)
}