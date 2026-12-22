use std::{collections::{HashMap, HashSet}, fs, num::IntErrorKind};

pub fn do_the_problem() -> (String, String) {
    let mut output = (String::from(""), String::from(""));

    output.0 = solve(String::from("swbchgpd"), 1267, 16);
    output.1 = solve(String::from("swbchgpd"), 1267 + 100000000000000, 16);

    output
}

fn solve(seed: String, start: i64, length: i64) -> String {
    let mut password = String::from("");
    for i in (start - 2)..(start + length - 2) {
        password.push(find(i + 1, &seed));
    }
    password
}

fn find(index: i64, seed: &String) -> char {
    println!("{}", index);
    if index < seed.len() as i64 {
        return seed.chars().nth(index as usize).expect("");
    }

    let bucket: i64 = ((-1f64 + f64::sqrt((1 + 8*(index - seed.len() as i64)) as f64)) / 2f64) as i64;
    let starting_index = (bucket * bucket + bucket) / 2;
    let length = bucket + 1;
    let inverse = -((index - seed.len() as i64) - starting_index) + bucket;

    return find(length + inverse - 1, &seed);
}