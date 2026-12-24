use super::{read_file_input, part1};

#[test]
fn test(){
    let (known, from_unknowns, between_unknowns, rules) = read_file_input("test.txt");

    let answer = part1(known, from_unknowns, between_unknowns);

    assert_eq!(part1(answer.clone()), (10185, 13797))

}