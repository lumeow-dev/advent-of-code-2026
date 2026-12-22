mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;

use std::time::SystemTime;

fn main() {
    let now = SystemTime::now();

    for i in (1..=8) {
        //run_day(i);
    }

    run_day(8);

    println!("Total time: {}ms", now.elapsed().unwrap().as_millis());
}

fn run_day(day_number: i32) {
    let now= SystemTime::now();
    let solution = match day_number {
        1 => day1::do_the_problem(),
        2 => day2::do_the_problem(),
        3 => day3::do_the_problem(),
        4 => day4::do_the_problem(),
        5 => day5::do_the_problem(),
        6 => day6::do_the_problem(),
        7 => day7::do_the_problem(),
        8 => day8::do_the_problem(),
        _ => {return;}
    };

    println!("Day {day_number} part 1: {}", solution.0);
    println!("Day {day_number} part 2: {}", solution.1);
    println!("Day {day_number} elapsed time: {} micros", now.elapsed().unwrap().as_micros());

}
