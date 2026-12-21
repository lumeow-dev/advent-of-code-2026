use std::{collections::{HashSet}, fs};

#[derive(Debug)]
enum ManipulationType {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Transform(i32, i32),
    Octal,
    Backspace,
}

pub fn do_the_problem() -> (String, String) {
    let mut output = (String::new(), String::new());

    let input = fs::read_to_string("input/day5.txt").expect("Could not read input");
    let ugly: String = input.trim().split("[").collect();
    let codes: Vec<String> = ugly.split("]").map(|s| String::from(s.trim())).filter(|n| n != "").collect();

    let mut manipulations: Vec<ManipulationType> = Vec::new();
    for code in codes {
        manipulations.push(convert_to_manipulation_type(code));
    }

    // Part 1
    let mut depth_3 = HashSet::<i32>::new();
    explore(0, &manipulations, &mut depth_3, 0, 4, false);
    let mut sum_part_1 = 0;
    for num in depth_3 {
        sum_part_1 += num;
    }
    output.0 = sum_part_1.to_string();

    // Part 2
    let mut all_creatable_numbers = HashSet::<i32>::new();
    explore(0, &manipulations, &mut all_creatable_numbers, 0, i32::MAX, true);
    let mut sum_part_2: i64 = 0;
    for num in all_creatable_numbers {
        sum_part_2 += num as i64;
    }
    output.1 = sum_part_2.to_string();

    output
}

// Depth first search through the graph of all possible numbers we can reach with a given set of manipulations
// Stop exploring deeper if we have already reached a node (no need to double up on work!)
fn explore(number: i32, manips: &Vec<ManipulationType>, set: &mut HashSet<i32>, depth: i32, max_depth: i32, lock: bool) {

    if depth >= max_depth {return;}
    if number >= 10000 {return;}         // If this number is greater than 5 digits, there is no need to continue
    if lock && set.contains(&number) {return;}   // If we have already explored this node, there is no need to continue

    // This is a new node of the graph, so we need to explore all of the possible next steps :)
    set.insert(number);
    
    for manip in manips {
        match manip {
            ManipulationType::Append(n) => explore(append(number, &n), manips, set, depth + 1, max_depth, lock),
            ManipulationType::Multiply(n) => explore(multiply(number, &n), manips, set, depth + 1, max_depth, lock),
            ManipulationType::Divide(n) => explore(divide(number, &n), manips, set, depth + 1, max_depth, lock),
            ManipulationType::Transform(a, b) => explore(transform(number, &a, &b), manips, set, depth + 1, max_depth, lock),
            ManipulationType::Octal => explore(octal(number), manips, set, depth + 1, max_depth, lock),
            ManipulationType::Backspace => explore(backspace(number), manips, set, depth + 1, max_depth, lock),
        }
    }
}

fn append(number: i32, appension: &i32) -> i32 {
    (number * 10) + appension
}

fn multiply(number: i32, multiplier: &i32) -> i32 {
    number * multiplier
}

fn divide(number: i32, divisor: &i32) -> i32 {
    number / divisor
}

fn transform(number: i32, a: &i32, b: &i32) -> i32 {
    let mut output = 0;
    let mut num = number;
    let mut multiplier = 1;

    loop {
        let last_digit = num % 10;
        num /= 10;

        if last_digit == *a {output += b * multiplier;}
        else {output += last_digit * multiplier}

        multiplier *= 10;

        if num == 0 {break;}
    }

    output
}

fn octal(number: i32) -> i32 {
    let mut output = 0;
    let mut num = number;
    let mut multiplier = 1;
    loop {
        output += (num % 8) * multiplier;
        num /= 8;
        multiplier *= 10;

        if num == 0 {break;}
    }

    return output;
}

fn backspace(number: i32) -> i32 {
    number / 10
}

// This might be THE worst parser in all of humanity </3
fn convert_to_manipulation_type(code: String) -> ManipulationType {
    if code == "bksp" {
        return ManipulationType::Backspace;
    }
    if code == "oct" {
        return ManipulationType::Octal;
    }
    if code.contains("->") {
        let A = String::from(code.chars().nth(0).expect("")).parse::<i32>().expect("");
        let B = String::from(code.chars().nth(3).expect("")).parse::<i32>().expect("");
        return ManipulationType::Transform(A, B);
    }
    if code.contains("*") {
        return ManipulationType::Multiply(String::from(code.chars().nth(1).expect("Impossible")).parse::<i32>().expect("Impossible"));
    }
    if code.contains("/") {
        return ManipulationType::Divide(String::from(code.chars().nth(1).expect("Impossible")).parse::<i32>().expect("Impossible"));
    }
    if code.parse::<i32>().is_ok() {
        return ManipulationType::Append(code.parse::<i32>().expect("Literally impossible"));
    }

    panic!("Error, invalid code, could not determine manipulation type for");
}