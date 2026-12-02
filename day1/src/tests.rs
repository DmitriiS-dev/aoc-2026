use super::most_common_ids_multiple;
use super::read_file_input_and_convert_to_vec;
use super::least_common_ids_multiple;

static FINAL_ANSWER: i64 = 186276;

static TEST_TWO_FINAL_ANSWER: i64 = 193050;

#[test]
fn test_most_and_least_common_ids(){
    let values = read_file_input_and_convert_to_vec("test.txt").expect("Failed to parse input");

    read_file_input_and_convert_to_vec("test.txt").expect("Failed to parse input");

    assert_eq!(most_common_ids_multiple(values.clone()), FINAL_ANSWER);
    assert_eq!(least_common_ids_multiple(values), TEST_TWO_FINAL_ANSWER);
}