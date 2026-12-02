use std::{collections::HashMap, fs::{self}};

pub fn main() {
    let input = fs::read_to_string("inputs/day1.txt").expect("couldn't read day1 input");

    let mut ids = Vec::<i32>::new();

    for line in input.lines() {
        ids.push(line.parse().unwrap());
    }

    let id_count = get_id_count(&ids);

    let mut sorted: Vec<_> = id_count
        .iter()
        .map(|(k, v)| (*k, *v)) // store the underlying value instead of the reference
        .collect();

    sorted.sort_by_key(|&(_, val)| val); // takes 2nd value from tuple to use to sort

    // get a slice for the last 3 elements
    // will panic if not enough elements
    let last_3 = &sorted[sorted.len() - 3..]; 
    let res1: i32 = last_3
        .iter()
        .map(|&(a, _)| a) // map the array to just 1st value of tuple
        .product();

    let first_3 = &sorted[..3];
    let res2: i32 = first_3.iter().map(|&(a, _)| a).product();

    println!("part 1: {}", res1);
    println!("part 2: {}", res2);
}

fn get_id_count(ids: &[i32]) -> HashMap<i32, i32> {
    let mut id_count = HashMap::<i32, i32>::new();
    for id in ids {
        // get the hm entry for the id, insert 0 if it doesn't exist
        let count = id_count.entry(*id).or_insert(0);
        *count += 1;
    };

    id_count
}
