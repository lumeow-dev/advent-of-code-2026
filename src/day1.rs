use std::fs;

struct NumberCount {
    number: i32,
    count: i32,
}

pub fn do_the_problem() -> (String, String) {
    let mut output = (String::new(), String::new());

    let input = fs::read_to_string("input/day1.txt")
        .expect("Unable to read input file");
    
    let mut integers: Vec<i32> = input.split("\n").map(|s| s.trim().parse::<i32>().expect("Input line is not an int")).collect::<Vec<i32>>();
    integers.sort();

    let mut current: i32 = *integers.get(0).expect("ehruygire");
    let mut count: i32 = 0;
    let mut counts: Vec<NumberCount> = Vec::new();
    for i in integers {
        if i != current {
            counts.push(NumberCount{number: current, count: count});
            current = i;
            count = 0;
        }

        count += 1;
    }

    counts.sort_by(|a, b| b.count.cmp(&a.count));
    output.0 = (counts.get(0).expect("index 0 does not exist").number * counts.get(1).expect("index 1 does not exist").number * counts.get(2).expect("index 2 does not exist").number).to_string();

    // Part 2
    counts.reverse();
    output.1 = (counts.get(0).expect("index 0 does not exist").number * counts.get(1).expect("index 1 does not exist").number * counts.get(2).expect("index 2 does not exist").number).to_string();

    output
}