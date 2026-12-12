use std::fs::File;
use std::io::{BufReader, BufRead};
use std::collections::{HashSet, HashMap};
use regex::Regex;


fn read_file_input(file_path: &str) -> Vec<String>{
    // more efficient way to read files (because we dont load it into mem but here its pointless)
    let mut content = Vec::new();

    let file = File::open(file_path).expect("Error opening file");

    let reader = BufReader::new(file);
    
    for line in reader.lines(){
        let line = line.expect("Error reading line");

        for word in line.split_whitespace(){
            content.push(word.to_owned());
        }

    }

    //worth remembering:

    //text.split(' ');
    // ["hello", "", "world\trust"]

    //text.split_whitespace();
    // ["hello", "world", "rust"]

    // let text = "hello"; // &str

    // let a = text.to_owned();  // String
    // let b = text.to_string(); // String
    // let c = text.clone();     // &str

    content

}

fn _check_is_four_digit(num: usize) -> bool{
    if num >= 10_000{
        false
    } else {
        true
    }
}

fn _get_next_vals_btn(
    values: &HashSet<usize>,
    numbers: &HashSet<usize>,
    change_num_rule: &HashMap<usize, usize>,
    division: &HashSet<usize>,
    mult: &HashSet<usize>,
    oct: bool,
    bksp: bool
    ) -> HashSet<usize>{

    let mut results: HashSet<usize> = HashSet::new();
    
    for &val in values{

        //starting numbers:
        for &num in numbers {
            let next = if val == 0 {
                num
            } else {
                val * 10 + num
            };
            
            if _check_is_four_digit(next){
                results.insert(next);
            }
        }

        if oct{
            let temp = format!("{:o}", val).parse().unwrap();
            if _check_is_four_digit(temp){
                results.insert(temp);
            }
        }
        if bksp && val >= 10{
            let temp = val / 10;
            if _check_is_four_digit(temp){
                results.insert(temp);
            }
        }
        for &div in division{
            let temp = val / div;
            if _check_is_four_digit(temp){
                results.insert(temp);
            }
        }
        for &m in mult{
            let temp = val * m;
            if _check_is_four_digit(temp){
                results.insert(temp);
            }
        }
        
        for (key, replacement) in change_num_rule{
            let temp = val.to_string().replace(
                &key.to_string(),
                &replacement.to_string()
            ).parse().unwrap();
            if _check_is_four_digit(temp){
                results.insert(temp);
            }
        }

    }

    results
}

fn part1(input: Vec<String>) -> usize{
    let re = Regex::new(r"[0-9]").unwrap();

    //rules:
        // X->Y
        // *X multiplication
        // /X division
        // X addition
        // bksp
        // oct

    let mut numbers: HashSet<usize> = HashSet::new(); // X
    let mut change_num_rule: HashMap<usize, usize> = HashMap::new(); // X->Y
    let mut division: HashSet<usize> = HashSet::new(); // div
    let mut mult: HashSet<usize> = HashSet::new(); // mult
    let mut oct = false;
    let mut bksp = false;
    


    //populate the sets and maps:
    for btn in input {
        if btn.contains("->") {
            let parts: Vec<&str> = btn.split("->").collect();
            let x: usize = parts[0].chars().last().unwrap().to_string().parse().unwrap();
            let y: usize = parts[1].chars().next().unwrap().to_string().parse().unwrap();
            change_num_rule.insert(x,y);
        }
        else if btn.contains('*'){
            let btn = btn.trim_matches(['[', ']']);
            let num: usize = btn.split('*').nth(1).unwrap().parse().unwrap();
            mult.insert(num);
        }
        else if btn.contains('/'){
            let btn = btn.trim_matches(['[', ']']);
            let num: usize = btn.split('/').nth(1).unwrap().parse().unwrap();
            division.insert(num);
        }
        else if re.is_match(&btn) {
            let num = btn.chars().nth(1).unwrap().to_string().parse().unwrap();
            numbers.insert(num);
        }
        else if btn.contains("oct") {
            oct = true;
        }
        else if btn.contains("bksp") {
            bksp = true;
        }
        
    }

    let mut results: HashSet<usize> = HashSet::from([0]);
    let mut next_values: HashSet<usize> = HashSet::from([0]);

    for _ in 0..3 {
        let all_possible_values = _get_next_vals_btn(
            &next_values,
            &numbers,
            &change_num_rule,
            &division,
            &mult,
            oct,
            bksp
        );

        for &val in &all_possible_values{
            results.insert(val);
        }
        next_values = all_possible_values;

    }

    let mut count = 0;
    for num in results{
        count += num;
    }
    count
}


fn part2(input: Vec<String>) -> usize{

    let mut numbers: HashSet<usize> = HashSet::new(); // X
    let mut change_num_rule: HashMap<usize, usize> = HashMap::new(); // X->Y
    let mut division: HashSet<usize> = HashSet::new(); // div
    let mut mult: HashSet<usize> = HashSet::new(); // mult
    let mut oct = false;
    let mut bksp = false;
    
    //populate the sets and maps:
    for btn in input {
        if btn.contains("->") {
            let parts: Vec<&str> = btn.split("->").collect();
            let x: usize = parts[0].chars().last().unwrap().to_string().parse().unwrap();
            let y: usize = parts[1].chars().next().unwrap().to_string().parse().unwrap();
            change_num_rule.insert(x,y);
        }
        else if btn.contains('*'){
            let btn = btn.trim_matches(['[', ']']);
            let num: usize = btn.split('*').nth(1).unwrap().parse().unwrap();
            mult.insert(num);
        }
        else if btn.contains('/'){
            let btn = btn.trim_matches(['[', ']']);
            let num: usize = btn.split('/').nth(1).unwrap().parse().unwrap();
            division.insert(num);
        }
        else if Regex::new(r"[0-9]").unwrap().is_match(&btn) {
            let num = btn.chars().nth(1).unwrap().to_string().parse().unwrap();
            numbers.insert(num);
        }
        else if btn.contains("oct") {
            oct = true;
        }
        else if btn.contains("bksp") {
            bksp = true;
        }
        
    }

    let mut results: HashSet<usize> = HashSet::from([0]);
    let mut history: HashSet<usize> = HashSet::new();
    let mut next_values: HashSet<usize> = HashSet::from([0]);


    loop {
        let all_possible_values = _get_next_vals_btn(
            &next_values,
            &numbers,
            &change_num_rule,
            &division,
            &mult,
            oct,
            bksp
        );

        let new_values: HashSet<usize> = all_possible_values.difference(&history).copied().collect();

        if new_values.is_empty() {
            break;
        }

        history.extend(&new_values);
        results.extend(&new_values);
        next_values = new_values;


    }

    results.iter().sum()
    
}

fn main() {

    let input = read_file_input("puzzle.txt");


    println!("{:?}", input);


    println!("{}", part1(input.clone()));

    println!("{}", part2(input.clone()));

}


#[cfg(test)]
mod tests;