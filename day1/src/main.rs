use std::fs;
use std::collections::HashMap;
use std::collections::BinaryHeap;
use std::cmp::Ordering;
use std::cmp::Reverse;


#[derive(PartialEq, Eq)]
struct ItemIDCount{
    id: i64,
    count: usize,
}
impl Ord for ItemIDCount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.count.cmp(&other.count)
    }
}

impl PartialOrd for ItemIDCount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}


fn read_file_input_and_convert_to_vec(file_path: &str) -> Result<Vec<i64>, std::num::ParseIntError> {
    let contents = fs::read_to_string(file_path).expect("Failed to read file");

    let values = contents
        .lines()
        .map(str::parse::<i64>)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(values)
}


// Part 1 Method:
fn most_common_ids_multiple(values: Vec<i64>) -> i64{
    let mut hashmap = HashMap::<i64, usize>::new();
    let mut heap = BinaryHeap::<ItemIDCount>::new();

    for value in values {
        if hashmap.get(&value).is_none(){
            hashmap.insert(value, 1);
        }
        else{
            let current_val = hashmap.get_mut(&value).unwrap();
            *current_val += 1
        }
    }

    for (id, count) in hashmap{
        heap.push(ItemIDCount{id, count});
    }

    let mut total = 1;
    
    for _i in 0..3{
        total *= heap.pop().unwrap().id;
    }
    
    total
}


// Part 2 Method:
fn least_common_ids_multiple(values: Vec<i64>) -> i64 {
    let mut hashmap = HashMap::<i64, usize>::new();
    let mut minheap = BinaryHeap::<Reverse<ItemIDCount>>::new();

    for value in values{
        if hashmap.get(&value).is_none(){
            hashmap.insert(value, 1);
        }
        else{
            let current_val = hashmap.get_mut(&value).unwrap();
            *current_val += 1;
        }
    }

    for (id, count) in hashmap{
        let item = ItemIDCount{id: id, count: count};
        minheap.push(Reverse(item))
    }


    let mut total = 1;
    for _i in 0..3{
        total *= minheap.pop().unwrap().0.id;
    }

    total

}



fn main() {
    let parsed_input = read_file_input_and_convert_to_vec("puzzle.txt").expect("Failed to parse input");

    println!("Most common IDs product: {}", most_common_ids_multiple(parsed_input.clone()));

    println!("Least common IDs product: {}", least_common_ids_multiple(parsed_input.clone()));
}



#[cfg(test)]
mod tests;
