use super::{read_file_input, part1, part2};


#[test]
fn test_part1(){
    let test_input = read_file_input("test.txt");

    assert_eq!(part1(test_input.clone()), 4268);

    assert_eq!(part2(test_input.clone()), 35332647);

}