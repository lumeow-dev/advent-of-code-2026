use std::fs;

pub fn do_the_problem() -> (String, String) {
    let mut output = (String::new(), String::new());

    let input = fs::read_to_string("input/day2.txt").expect("Could not read file input");

    output.0 = get_total_dist_based_on_program(&input).to_string();

    // Part 2. Really we just need to sort the input in the order rvbgyo and then do the exact same thing again
    let mut chars = input.chars().collect::<Vec<char>>();
    chars.sort_by(|a, b| nmod(colour(b) - 1, 6).cmp(&nmod(colour(a) - 1, 6)));

    output.1 = get_total_dist_based_on_program(&String::from_iter(chars.iter())).to_string();

    return output;
}

fn get_total_dist_based_on_program(input: &String) -> i32 {
    let mut curr = 0;
    let mut distance = 0;

    for c in input.chars() {
        let new = colour(&c);

        // If the new number is greater than where we are, we simply need to travel the distance there
        // If it is less, we need to "wrap around", so we add the distance to the end + the distance to the new value
        if new > curr {
            distance += new - curr;
        } else {
            distance += (5 - curr) + new + 1;
        }
        curr = new;
    }

    return distance;
}

fn colour(c: &char) -> i32 {
    return match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => {print!("Error"); 0}
    };
}

// Negative mod
fn nmod(a: i32, b: i32) -> i32 {
    return ((a % b) + b) % b;
}