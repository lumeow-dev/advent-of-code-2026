use regex::{Regex, regex};
use std::{collections::{HashMap, HashSet}, fs, num::IntErrorKind};

#[derive(Debug, Copy, Clone, Eq, Hash, PartialEq)]
struct Pos {
    x: i32,
    y: i32
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Info {
    At{name: String, pos: Pos},
    Between{name: String, a: String, b: String},
    From{name: String, offset: Pos, from: String},
}

#[derive(Debug, Clone)]
struct Node {
    name: String,
    rules: Vec<Info>,
    position: Option<Pos>,
}

pub fn do_the_problem() -> (String, String) {

    let mut code_working: bool = false;

    if !code_working {
        code_working = true;
    }


    let mut output = (String::new(), String::new());
    
    let input = fs::read_to_string("input/day7.txt").expect("Could not read input");
    let lines = input.split("\n").map(|s| String::from(s.trim())).collect::<Vec<String>>();
    let mut nodes: HashMap<String, Node> = HashMap::new();

    for line in lines {
        let response = parse_line(&line);

        match response.clone() {
            Info::At{name, pos} => {
                nodes.entry(name).or_insert_with_key(|name| Node {name: name.clone(), rules: vec![], position: None}).rules.push(response.clone());
            },
            Info::Between{name, a, b} => {
                nodes.entry(name).or_insert_with_key(|name| Node {name: name.clone(), rules: vec![], position: None}).rules.push(response.clone());
                nodes.entry(a).or_insert_with_key(|name| Node {name: name.clone(), rules: vec![], position: None}).rules.push(response.clone());
                nodes.entry(b).or_insert_with_key(|name| Node {name: name.clone(), rules: vec![], position: None}).rules.push(response.clone());
            },
            Info::From{name, offset, from} => {
                nodes.entry(name).or_insert_with_key(|name| Node {name: name.clone(), rules: vec![], position: None}).rules.push(response.clone());
                nodes.entry(from).or_insert_with_key(|name| Node {name: name.clone(), rules: vec![], position: None}).rules.push(response.clone());           
            }
        }
    }

    //solve_name(String::from("SHOVEL"), &nodes);
    solve_name(String::from("X"), &nodes);

    output
}

fn solve_name(start: String, nodes: &HashMap<String, Node>) {
    // First, find all of the names connected our name
    let mut explored_names: HashSet<String> = HashSet::new();
    let mut frontier: Vec<String> = vec![start.clone()];
    let mut matrix_info: HashSet<(Info)> = HashSet::new();

    let mut length = 0;
    while let Some(curr) = frontier.pop() {

        let Some(curr_node) = nodes.get(&curr) else {continue};
        for rule in &curr_node.rules {
            matrix_info.insert(rule.clone());
            match rule {
                Info::At{name, pos} => {
                    if !explored_names.contains(name) {explored_names.insert(name.clone()); frontier.push(name.clone());}
                },
                Info::Between{name, a, b} => {
                    if !explored_names.contains(name) {explored_names.insert(name.clone()); frontier.push(name.clone());}
                    if !explored_names.contains(a) {explored_names.insert(a.clone()); frontier.push(a.clone());}
                    if !explored_names.contains(b) {explored_names.insert(b.clone()); frontier.push(b.clone());}
                },
                Info::From{name, offset, from} => {
                    if !explored_names.contains(name) {explored_names.insert(name.clone()); frontier.push(name.clone());}
                    if !explored_names.contains(from) {explored_names.insert(from.clone()); frontier.push(from.clone());}
                }
            }
        }
        length += 1;
        //if length > 50 {break;}
    } 

    // Construct a matrix using all of these rules and names
    let mut matrix = Matrix::new(explored_names.clone());
    let width = matrix.width;
    for curr in matrix_info {
        let mut row: Vec<i32> = vec![0; width as usize];
        match curr {
            Info::At{name, pos} => {
                let name_pos = matrix.get_pos(&name).expect("");
                row[name_pos as usize] = 1; 
                row[(width-2) as usize] = pos.x;
                row[(width-1) as usize] = pos.y;
            },
            Info::From{name, offset, from} => {
                let from_pos = matrix.get_pos(&from).expect("");
                let name_pos = matrix.get_pos(&name).expect("");
                row[name_pos as usize] = 1; 
                row[from_pos as usize] = -1;
                row[(width-2) as usize] = offset.x;
                row[(width-1) as usize] = offset.y;
            },
            Info::Between{name, a, b} => {
                let a_pos = matrix.get_pos(&a).expect("");
                let b_pos = matrix.get_pos(&b).expect("");
                let name_pos = matrix.get_pos(&name).expect("");
                row[a_pos as usize] = -1;
                row[b_pos as usize] = -1;
                row[name_pos as usize] = 2;
            }
        }
        matrix.insert_new_row(row);
    }

    
    // Solve the matrix
    matrix.RREF();
    //matrix.print();
    
    println!("Matrix: width: {}, height: {}", matrix.width, matrix.height);
    //println!("Names: {:?} also {}", explored_names, explored_names.len());
    println!("Meow {:?}", matrix.get_RREF_row(&start));

    // Solve the free variables

    // Return the position of the original name
}

fn parse_line(line: &str) -> Info {
    // From
    let from = regex!("(?<name>[A-Z]+) is (?<posx>[+-]?\\d+),(?<posy>[+-]?\\d+) from (?<from>[A-Z]+)");
    if from.is_match(line) {
        let Some(caps) = from.captures(line) else {panic!("Should be impossible")};
        let f = Info::From{name: String::from(&caps["name"]), offset: Pos{x: caps["posx"].parse::<i32>().expect("Input posx not an int"), y: caps["posy"].parse::<i32>().expect("Input posy not an int")}, from: String::from(&caps["from"])};
        return f;
    } 

    let between = regex!("(?<name>[A-Z]+) is between (?<a>[A-Z]+) and (?<b>[A-Z]+)");
    if between.is_match(line) {
        let Some(caps) = between.captures(line) else {panic!("Should be impossible")};
        let b = Info::Between{name: String::from(&caps["name"]), a: String::from(&caps["a"]), b: String::from(&caps["b"])};
        return b;
    }

    let at = regex!("(?<name>[A-Z]+) is at (?<posx>[-+]?\\d+),(?<posy>[-+]?\\d+)");
    if at.is_match(line) {
        let Some(caps) = at.captures(line) else {panic!("Should be impossible")};
        let a = Info::At{name: String::from(&caps["name"]), pos: Pos{x: caps["posx"].parse::<i32>().expect("Input posx not an int"), y: caps["posy"].parse::<i32>().expect("Input posy not an int")}};
        return a;
    }

    println!("Error {}", line);
    return Info::At{name: String::from("Error"), pos: Pos{x: 0, y: 0}};
}

struct Matrix {
    matrix: Vec<Vec<i32>>,  // Outer vec stores rows
    columns: Vec<String>,
    width: i32,
    height: i32,
}

impl Matrix {

    fn new(names: HashSet<String>) -> Matrix {
        Matrix{matrix: Vec::new(), columns: Vec::from_iter(names.iter().cloned()), width: (names.len() as i32) + 2, height: 0}
    }

    fn REF(&mut self) -> Result<(), ()> {
        let mut top = 0;
        let height = self.height;
        let width = self.width;

        for column in 0..width - 2 {

            // Find first non zero row in column
            let mut curr_row_index = -1;
            for row in top..height {
                if self.get(row, column).ok_or(())? != 0 {
                    curr_row_index = row;
                    break;
                } 
            }
            if curr_row_index == -1 {continue;}

            // Swap to top most position
            self.swap(curr_row_index, top);
            curr_row_index = top;
            top += 1;

            // Eliminate downwards. Find the lcm between a and b, multiply each by that, and then sub them
            for row in top..height {
                //self.print();
                let Some(v_b) = self.get(row, column) else {continue}; // Continue if it doesn't exist for whatever reason
                if v_b == 0 {continue;} // Unnecessary if this row already has a 0 in this column
                let Some(v_a) = self.get(curr_row_index, column) else {continue;};

                // Find lcm
                let lcm = lcm(v_a, v_b);

                // Multiply both by this
                self.mult(curr_row_index, lcm / v_a)?;
                self.mult(row, lcm / v_b)?;
                
                self.sub_rows(row, curr_row_index)?;

                // Divide back a to keep numbers small
                self.div(curr_row_index, lcm / v_a)?;
            }
        }                       

        Ok(())
    }
    
    fn RREF(&mut self) -> Result<(), ()> {
        self.REF()?;

        let width = self.width;
        let height = self.height;

        for row in (0..height).rev() {
            //println!("Here");
            // Find first non zero value
            let mut leading_column = -1;
            for column in 0..width-2 {
                let a = self.get(row, column).ok_or(())?;
                if a != 0 {
                    leading_column = column;
                    break;
                }
            }
            if leading_column == -1 {continue;}

            let leading_value = self.get(row, leading_column).ok_or(())?;
            // Eliminate upwards
            for i in (0..row).rev() {
                //println!("Eliminating row {i}");
                let b = self.get(i, leading_column).ok_or(())?;
                if b == 0 {continue;}

                // Get lcm
                let lcm = lcm(leading_value, b);

                // Multiply them
                self.mult(row, lcm / leading_value)?;
                self.mult(i, lcm / b)?;

                // Eliminate
                self.sub_rows(i, row)?;

                // Undo it
                self.div(row, lcm / leading_value)?;
                self.lessen(i);
            }

            // Cleanup row
            self.lessen(row)?;
            // Make positive if leading value is zero
            if self.get(row, leading_column).ok_or(())?.signum() == -1 {
                self.negate(row)?;
            }
        }

        Ok(())
    }

    fn insert_new_row(&mut self, new_row: Vec<i32>) -> Result<(), ()> {
        if self.width as usize != new_row.len() {return Err(())}

        self.matrix.push(new_row);
        self.height += 1;
        Ok(())
    }

    fn get_pos(&self, name: &String) -> Option<i32> {
        for (i, n) in self.columns.iter().enumerate() {
            if n == name {return Some(i as i32)}
        }
        return None
    }

    fn get_RREF_row(&self, name: &String) -> Option<&Vec<i32>> {
        let column = self.get_pos(name)?;
        for i in 0..self.height {
            let value = self.get(i, column)?;
            if value != 0 {
                return Some(&(self.matrix[i as usize]));
            }
        }

        None
    }
    
    fn get_row(&mut self, i: i32) -> Option<&Vec<i32>> {
        return self.matrix.get(i as usize);
    }

    fn get_row_mut(&mut self, i: i32) -> Option<&mut Vec<i32>> {
        return self.matrix.get_mut(i as usize);
    }

    fn get(&self, row: i32, column: i32) -> Option<i32> {
        if row > self.height {return None}
        if column > self.width {return None}        
        return self.matrix.get(row as usize).and_then(|row| row.get(column as usize)).copied();
    }

    // a = a + b
    fn add_rows(&mut self, a: i32, b: i32) -> Result<(), ()> {
        //println!("Adding {a} by {b}");
        let width = self.width;

        let row_b = self.get_row(b).ok_or(())?.clone();
        let mut row_a = self.get_row_mut(a).ok_or(())?;

        if row_a.len() != row_b.len() || row_a.len() != (width as usize) {return Err(())}

        for i in 0..width {
            row_a[i as usize] = row_a[i as usize] + row_b[i as usize];
        }

        Ok(())
    }

    // a = a - b
    fn sub_rows(&mut self, a: i32, b: i32) -> Result<(), ()> {
        //println!("Subbing {a} by {b}");
        let width = self.width;

        let row_b = self.get_row(b).ok_or(())?.clone();
        let mut row_a = self.get_row_mut(a).ok_or(())?;

        if row_a.len() != row_b.len() || row_a.len() != (width as usize) {return Err(())}

        for i in 0..width {
            row_a[i as usize] = row_a[i as usize] - row_b[i as usize];
        }

        Ok(())
    }

    // a = -a
    fn negate(&mut self, a: i32) -> Result<(), ()> {
        //println!("Negating row {a}");
        let width = self.width;
        let mut row = self.get_row_mut(a).ok_or(())?;
        if row.len() != (width as usize) {return Err(())}

        for i in 0..width {
            row[i as usize] *= -1;
        }
        Ok(())
    }

    // a = a * b 
    fn mult(&mut self, a: i32, multiplier: i32) -> Result<(), ()> {
        //println!("Multing {a} by {multiplier}");

        if multiplier == 0 {return Ok(())}
        let width = self.width;
        let mut row = self.get_row_mut(a).ok_or(())?;
        if row.len() != (width as usize) {return Err(())}

        for i in 0..width {
            row[i as usize] *= multiplier;
        }
        Ok(())
    }

    // a = a / b
    // Only works if everything is perfectly divisible btw :) 
    fn div(&mut self, a: i32, divider: i32) -> Result<(), ()> {
        //println!("Dividing {a} by {divider}");
        if divider == 0 {return Ok(())}

        let width = self.width;
        let mut row = self.get_row_mut(a).ok_or(())?;
        if row.len() != (width as usize) {return Err(())}

        // Check pass
        for i in 0..width {
            if row[i as usize] % divider != 0 {return Err(())} 
        }
        for i in 0..width {
            row[i as usize] /= divider;
        }

        Ok(())
    }

    // a = b, b = a
    fn swap(&mut self, a: i32, b: i32) {
        //println!("Swapping {a} and {b}");
        self.matrix.swap(a as usize, b as usize);
    }

    // divides a by the rows gcd
    fn lessen(&mut self, a: i32) -> Result<(), ()> {
        //println!("Lessening {a}");
        let mut least = gcd(self.get(a,0).ok_or(())?, self.get(a, 1).ok_or(())?);
        
        let width = self.width;
        for i in 2..width {
            least = gcd(least, self.get(a, i).ok_or(())?);
        }

        self.div(a, least)?;
        Ok(())
    }

    fn print(&self) {
        println!("-----------------");
        for row in 0..self.height {
            for column in 0..self.width {
                print!("{:<4} ", self.get(row, column).expect("Nothing found while printing"));
            }
            print!("\n");
        }
    }
}

fn lcm(a: i32, b: i32) -> i32 {
    if a == 0 || b == 0 {return 0;}
    return (a * b) / gcd(a,b);
}

fn gcd(a: i32, b: i32) -> i32 {
    let mut aa = a;
    let mut bb = b;
    if a.is_negative() {aa = -a;}
    if b.is_negative() {bb = -b;}

    if (bb == 0) {return aa}
    gcd(bb, aa % bb)
}