use std::fs;

fn read_file_input(file_path: &str) -> Vec<String> {
    let contents = fs::read_to_string(file_path).expect("Error reading file");
    
    contents.lines().map(|line| line.chars().collect()).collect()

}

fn part1(input: Vec<String>) -> usize{
    let mut count = 0;

    for line in input {
        for mod_val in 1..=line.len(){
            let mut valid_count = true;
            let mut arr: Vec<char> = vec!['?'; mod_val];
            for (idx, c) in line.chars().enumerate(){
                if c == '?'{
                    continue;
                }
                else if arr[idx % mod_val] == '?'{
                    arr[idx % mod_val] = c;
                }
                else if arr[idx % mod_val] != c{
                    valid_count = false;
                    break;
                }
            }
            if valid_count{
                count += mod_val;
                break;
            }
        } 
    } 

    count
}


fn part2(input: Vec<String>) -> usize{
    let mut combined: String = input.iter().map(|s| s.as_str()).collect();

    for mod_val in 1..=combined.len(){
        let mut valid_count = true;
        let mut arr: Vec<char> = vec!['?'; mod_val];
        for (idx, c) in combined.chars().enumerate(){
            if c == '?'{
                continue;
            }
            else if arr[idx % mod_val] == '?'{
                arr[idx % mod_val] = c;
            }
            else if arr[idx % mod_val] != c{
                valid_count = false;
                break;
            }
        }
        if valid_count{
            return mod_val
        }
    } 

    0
}



fn main() {
    
    let input = read_file_input("puzzle.txt");



    println!("{}", part1(input.clone()));

    println!("{}", part2(input.clone()));
}



#[cfg(test)]
mod tests;