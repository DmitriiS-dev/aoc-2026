super::use::{read_file_input, part1};

#[tests]
fn test(){
    let input = read_file_input("test");

    let result = part1(&input);
    assert_eq!(result, 290521);
}