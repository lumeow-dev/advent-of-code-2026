use std::fs;
use std::io::Write;

struct number_count {
    number: i32,
    count: i32,
}

pub fn do_the_problem() {
    let input = fs::read_to_string("input/day1.txt")
        .expect("Unable to read input file");

    let mut integers: Vec<i32> = input.split("\n").map(|s| s.trim().parse::<i32>().expect("Not an int")).collect::<Vec<i32>>();
    integers.sort();

    let mut current: i32 = *integers.get(0).expect("ehruygire");
    let mut count: i32 = 0;
    let mut counts: Vec<number_count> = Vec::new();

    for i in integers {
        if i != current {
            counts.push(number_count{number: current, count: count});
            current = i;
            count = 0;
        }

        count += 1;
    }

    counts.sort_by(|a, b| b.count.cmp(&a.count));

    let result = counts.get(0).expect("fuck you").number * counts.get(1).expect("fuck you").number * counts.get(2).expect("fuck you").number;
    print!("{}\n", result);

    // Part 2
    counts.reverse();
    let result2 = counts.get(0).expect("fuck you").number * counts.get(1).expect("fuck you").number * counts.get(2).expect("fuck you").number;
    print!("{}\n", result2);

    return;

}