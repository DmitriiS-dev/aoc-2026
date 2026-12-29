use super::{read_file_input, part1, part2};

#[test]
fn test() {
    let input = read_file_input("test.txt");

    assert_eq!(part1(&input), 3545);

    let ans2 = part2(&input);
    println!("{}", ans2);
    assert_eq!(ans2, 40);
}