use std::fs::File;
use std::io::{BufRead, BufReader};



fn read_file_input(file_path: &str) -> (String, usize, usize){
    let file = File::open(file_path).expect("Error opening file");
    let reader = BufReader::new(file);

    let mut seed = String::new();
    let mut pass_start = 0;
    let mut pass_length = 0;


    for line in reader.lines(){
        let line = line.expect("Error reading line");

        if line.contains("Seed"){
            let (_, _seed) = line.split_once("Seed: ").unwrap();
            seed = _seed.to_string();
        }
        else if line.contains("Password start: "){
            let (_, _pass_start) = line.split_once("Password start: ").unwrap();
            pass_start = _pass_start.parse().unwrap();
        }
        else {
            let (_, _pass_length) = line.split_once("Password length: ").unwrap();
            pass_length = _pass_length.parse().unwrap();

        }
    }

    (seed, pass_start, pass_length)

}

fn part1(seed: String, start: usize, length: usize) -> String{

    let mut out = seed;

    let mut count = 1;
    while out.len() < (start+length){
        let rev_slice: String = (out[count-1..(count-1)+count]).chars().rev().collect();
        out.push_str(&rev_slice);
        count += 1;
    }


    out[start-1..start-1+length].to_string()

}


fn part2(seed: String, start: usize, length: usize) -> String{
    let mut password = String::new();


    for i in 0..length{
        let mut current_position = 100_000_000_000_000 + start + i;

        while current_position > seed.len(){
            let pos_without_seed = current_position - seed.len();

            //quadratic formula to work out step number:
            let step_number = (((1.0 + 8.0 * pos_without_seed as f64).sqrt() - 1.0) / 2.0).ceil() as usize;
            let letters_added_by_end_of_step = step_number * (step_number+1) / 2;

            let distance_from_end_of_chunk = letters_added_by_end_of_step - pos_without_seed;
            current_position = step_number + distance_from_end_of_chunk;

        }

        password.push(seed.chars().nth(current_position - 1).unwrap());

    }

    password

}

fn main() {
    
    let (seed, pass_start, pass_length) = read_file_input("puzzle.txt");


    let ans = part1(seed.clone(), pass_start, pass_length);

    println!("{}", ans);

    println!("{}", part2(seed.clone(), pass_start, pass_length));

}
