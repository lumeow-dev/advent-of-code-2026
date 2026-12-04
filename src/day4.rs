use std::fs;
use std::time::SystemTime;

pub fn do_the_problem() {
    let now= SystemTime::now();

    let input = fs::read_to_string("input/day4.txt").expect("Could not read input");
    let barcodes: Vec<String> = input.split("\n").map(|n| String::from(n.trim())).collect();

    let mut total = 0;
    for line in barcodes {
        total += solve_barcode(&line);
    }

    println!("Day 4 Part 1: {total}");
    println!("Day 4 Part 2: {}", solve_barcode(&input.split("\n").map(|n| n.trim()).collect::<String>()));
    println!("Day 4 elapsed time: {}ms", now.elapsed().unwrap().as_millis());
}

fn solve_barcode(barcode: &String) -> i32 {
    // We go from a size 1 solution to size n solution and return the first valid solution we find.
    // To determine if a solution is valid, we loop through the barcode
    // When we find a non ? character, we determine its ending location using index % curr_size
    // We then go to that in the potential solution, and if the slot is empty or is the same character, the solution is stil valid
    // If the slot is filled with a different character, the solution is invalid and we increase the size
    // If we reach the end of the string and everything is valid, that is the minimum size, and we can return that value!

    let barcode_length = barcode.len();

    'new_size: for size in 1..=barcode_length {
        let mut solution: Vec<char> = vec!['?'; size];

        for (i, c) in barcode.chars().enumerate() {
            if c == '?' {continue;}
            let final_position = i % size;

            
            if solution[final_position] != '?' && solution[final_position] != c {continue 'new_size;}

            // Yippee! Our solution is stil valid!
            solution[final_position] = c;
        }

        return size as i32;
    }

    // This should be impossible to reach
    return 0;
}