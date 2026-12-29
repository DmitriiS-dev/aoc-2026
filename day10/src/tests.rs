use::super::{read_file_input, part1};


#[tests]
fn tests(){
    let input = super::read_file_input("test");
    let result = part1(input);
    assert_eq!(&result, 48384);
}