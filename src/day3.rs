use std::fs;

pub fn do_the_problem() {
    let input = fs::read_to_string("input/day3.txt").expect("Could not read input");
    let grid: Vec<String> = input.split("\n").map(|s| String::from(s.trim())).collect();

    let mut total = 0;

    for (line_index, line) in grid.iter().enumerate() {
        for (width_index, c) in line.chars().enumerate() {
            if c != '#' {continue;}

            // We are at tree one. Let us now find tree two
            let rest = &line[width_index+1..];
            for (distance, cc) in rest.chars().enumerate() {
                if cc != '#' {continue;}

                // We are now at tree 2. Let us now check if the two other corners of the square are present
                let mut comparison_line = match grid.get(line_index + distance + 1) {
                    Some(n) => n,
                    None => continue,
                }.chars();

                // Check if the bottom left and bottom right cells are also trees
                if  comparison_line.nth(width_index).unwrap() == '#' && 
                    comparison_line.nth(distance).unwrap() == '#' {
                        total += 1;
                }
            }
        }
    }

    println!("Part 1: {total}");

    // Part two!!!
    struct Tree {
        x: usize,
        y: usize,
    }

    // It seems we now need to check every combo of trees, unlike part 1.
    // So, first, we're going to get every tree into a list
    let mut trees: Vec<Tree> = Vec::new();
    for (y, line) in grid.iter().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c != '#' {continue;}

            trees.push(Tree{x: x, y: y});
        }
    }

    let mut total_two= 0;
    // For each pair of trees, check if there are corresponding trees in the two mirrored points.
    // Ignore if either of the mirrored points are out of bounds, or if they are not a tree
    for (i, tree_one) in trees.iter().enumerate() {
        let rest = &trees[i+1..];
        for tree_two in rest {
            if tree_two.x <= tree_one.x {continue;}

            let dx = tree_two.x - tree_one.x;
            let dy = tree_two.y - tree_one.y;

            // This is so stupid but it's necessary because rust won't let me index with an i32
            // But we have to account for the indices being negative! So. Here we are. So fucking ugly
            let line_one = tree_one.x as i32 - dy as i32;
            let line_two = tree_two.x as i32 - dy as i32;
            if line_one < 0 || line_two < 0 {continue};

            let bottom_left: char = match grid.get(tree_one.y + dx).and_then(|b| b.chars().nth(tree_one.x - dy)) {
                Some(n) => n,
                None => continue
            };

            let bottom_right: char = match grid.get(tree_two.y + dx).and_then(|b| b.chars().nth(tree_two.x - dy)) {
                Some(n) => n,
                None => continue
            };

            if bottom_left == '#' && bottom_right == '#' {
                println!("Match found from {}:{} - {}:{}", tree_one.x, tree_one.y, tree_two.x, tree_two.y);
                total_two += 1;
            }
        }
    }
    
    println!("Part 2: {total_two}");
}