use std::fs;
use std::time::SystemTime;

struct Tree {
    x: usize,
    y: usize,
}

pub fn do_the_problem() {
    let now= SystemTime::now();

    let input = fs::read_to_string("input/day3.txt").expect("Could not read input");
    let grid: Vec<String> = input.split("\n").map(|s| String::from(s.trim())).collect();

    // First let us create a list of trees
    let mut trees: Vec<Tree> = Vec::new();
    for (y, line) in grid.iter().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {trees.push(Tree{x: x, y: y})};
        }
    }

    let mut total_one = 0;
    let mut total_two= 0;

    // For each pair of trees, check if there are corresponding trees in the two mirrored points.
    // Ignore if either of the mirrored points are out of bounds, or if they are not a tree
    // If the two trees are on the same y level, they count for both part 1 and 2
    // If they aren't, they only count for part 2
    for (i, tree_one) in trees.iter().enumerate() {
        let rest = &trees[i+1..];
        for tree_two in rest {
            if tree_two.x <= tree_one.x {continue;} // We only care about tree two's that are further to the right than tree one

            let dx = tree_two.x - tree_one.x;
            let dy = tree_two.y - tree_one.y;

            if tree_one.x < dy || tree_two.x < dy {continue}; // If the mirrored point x value will be negative, ignore

            let bottom_left = match grid.get(tree_one.y + dx).and_then(|b| b.chars().nth(tree_one.x - dy)) {
                Some(n) => n,
                None => continue
            };

            let bottom_right = match grid.get(tree_two.y + dx).and_then(|b| b.chars().nth(tree_two.x - dy)) {
                Some(n) => n,
                None => continue
            };

            if bottom_left == '#' && bottom_right == '#' {
                total_two += 1;
                if tree_one.y == tree_two.y {total_one += 1};
            }
        }
    }
    
    println!("Day 3 Part 1: {total_one}");
    println!("Day 3 Part 2: {total_two}");
    println!("Day 3 elapsed time: {}ms", now.elapsed().unwrap().as_millis());
}

