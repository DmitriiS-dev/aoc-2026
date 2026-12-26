super::use::{read_file_input, part1};

#[tests]
fn tests(){

    let (input, start, length) = read_file_input("test");

    let result = part1(&input, start, length);
    assert_eq!(result, 42);

}