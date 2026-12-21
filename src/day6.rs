use std::{collections::{HashMap, HashSet}, fs};

struct Node {
    id: i32,
    x: i32,
    y: i32,
    connections: HashSet<i32>,
    special_index: i32,
}

pub fn do_the_problem() -> (String, String) {
    let mut output: (String, String) = (String::from(""), String::from(""));

    // Parse the input into a graph
    let input = fs::read_to_string("input/day6.txt").expect("Could not read input");
    let lines = input.split("\n").collect::<Vec<&str>>().iter().map(|s| String::from(s.trim())).collect::<Vec<String>>();
    let mut graph: HashMap<i32, Node> = HashMap::new();

    for line in lines {
        let mut split_one = line.split("-").collect::<Vec<&str>>();

        let id = split_one.swap_remove(0).parse::<i32>().expect("Could not read id");

        let connections = split_one.get(0).expect("Invalid").split(",").collect::<Vec<&str>>();

        for connection in connections {
            let other_id = connection.parse::<i32>().expect("Invalid input");
            // We need to add us to the other node aswell
            manipulate_edge(id, other_id, &mut graph, true);
        }
    }
    
    // Now that we have all of the lights, we will now properly position them by spiraling inwards
    let mut corner = find_corner(&graph).expect("Could not find corner");
    let mut pos = (-20, -20);
    let mut last_corner = -1;
    loop {
        corner = ringular(corner, &mut graph, &mut pos);
        if corner == -1 {
            break;
        }
        last_corner = corner;
    }

    // Part 1
    output.0 = last_corner.to_string();

    // Now that we have all the proper x,y pairs, we will search through the 8 combinations of rotations and flips
    // Until we find a displacement that matches the problem description
    let mut displacement = (-1,-1);
    'outer: for _ in 0..=1 {
        for _ in 0..= 4 {
            match get_displacement(&graph) {
                Some(n) => {
                    displacement = n;
                    break 'outer;   
                }
                None => {
                    rotate(&mut graph);
                }
            }
        }

        flip(&mut graph);
    }

    // Apply the proper displacement
    displace(&mut graph, displacement);


    let tts = graph.get(&2026).expect("");
    output.1 = format!("{},{}", tts.x, tts.y);
    output
}

// Checks if the current layout of nodes can be linearly displaced into the problem statement
// If it can, it returns the necessary displacement
fn get_displacement(graph: &HashMap<i32, Node>) -> Option<(i32, i32)> {
    let node_1 = graph.get(&1).expect("");
    let displacement_1 = (47 - node_1.x, 30 - node_1.y);

    let node_2 = graph.get(&2).expect("");
    let displacement_2 = (29 - node_2.x, 59 - node_2.y);

    let node_3 = graph.get(&3).expect("");
    let displacement_3 = (56 - node_3.x, 35 - node_3.y);

    match displacement_1 == displacement_2 && displacement_2 == displacement_3 {
        true => Some(displacement_1),
        false => None,
    }
}

// Returns the next starting corner, or -1 when we have reached the end
fn ringular(starting_corner: i32, graph: &mut HashMap<i32, Node>, pos: &mut(i32, i32)) -> i32 {
    // Basically a base case. Returns -1 when we are at the center
    if graph.get(&starting_corner).expect("").connections.len() == 0 {
        return -1;
    }

    let mut visited: HashSet<i32> = HashSet::new();
    let mut curr_dir = 0; //0 = right, 1 = down, 2 = left, 3 = up
    let mut curr_id: i32 = starting_corner;
    let mut special_now = 0;

    loop {
        visited.insert(curr_id);
        
        // Get current node and update the x and y variables
        let curr_node = graph.get_mut(&curr_id).expect("");
        let connections_copy = curr_node.connections.clone();
        curr_node.x = pos.0;
        curr_node.y = pos.1;

        // Update pos and direction for next iteration
        // Note: Also changes direction when we are at the final light of this ring
        if curr_node.connections.len() == 1 || connections_copy.contains(&starting_corner) {
            curr_dir = (curr_dir + 1) % 4;
        }
        if curr_dir == 0        {pos.0 += 1;}   // Right
        else if curr_dir == 1   {pos.1 += 1;}   // Down
        else if curr_dir == 2   {pos.0 -= 1;}   // Left
        else                    {pos.1 -= 1;}   // Up
        
        // We have completed the circle when we reach back to the starting corner
        if connections_copy.contains(&starting_corner) {
            break;
        }
        
        // Find the edge with the least amount of connections
        let mut least_id = -1;
        let mut least_special = 300;
        let mut least_amount = 10000;
        for id in &connections_copy {
            let n = graph.get_mut(&id).expect("Yeah");
            if n.connections.len() < least_amount || (n.special_index != -1 && n.connections.len() == least_amount && n.special_index < least_special) {
                least_amount = n.connections.len();
                least_id = *id;
                least_special = n.special_index;
            }
            n.special_index = special_now;
        }

        // Remove the edge from curr to new. This is really only necessary so that we can check if we are
        // At the last light of the ring by seeing if connections has starting_corner in it
        manipulate_edge(curr_id, least_id, graph, false);
        
        // Go next
        curr_id = least_id;
        special_now += 1;
    }

    // Finally, to clean up, remove all connections to other nodes
    // This is necessary so that the next ring inwards can treat itself like it is the outermost ring
    // (AKA, the outmost ring should has no outward connections)
    let mut new_corner = -1;
    for id in visited {
        let connections = &graph.get(&id).expect("").connections.clone();
        for c in connections {
            if id == curr_id && *c != starting_corner {new_corner = *c;}
            manipulate_edge(id, *c, graph, false);
        }
    }

    new_corner
}

// Takes in two nodes and either adds a connection between them or removes them based on insert = true or false
// Also, instantiates nodes with default values if they are not present in the graph
fn manipulate_edge(a: i32, b: i32, graph: &mut HashMap<i32, Node>, insert: bool) {
    if !graph.contains_key(&a) {
        graph.insert(a, Node{id: a, x: -1, y: -1, connections: HashSet::new(), special_index: -1});
    }
    if !graph.contains_key(&b) {
        graph.insert(b, Node{id: b, x: -1, y: -1, connections: HashSet::new(), special_index: -1});
    }

    let a_node = graph.get_mut(&a).expect("Must be present");

    if insert {
        a_node.connections.insert(b);
    } else {
        a_node.connections.remove(&b);
    }
    
    let b_node = graph.get_mut(&b).expect("Must be present");
    
    if insert {
        b_node.connections.insert(a);
    } else {
        b_node.connections.remove(&a);
    }
}

// Rotates the whole graph around the center
fn rotate(graph: &mut HashMap<i32, Node>) {
    for node in graph.values_mut() {
        let x = node.x;
        node.x = -node.y;
        node.y = x;
    }
}

// Flips the whole graph along the y axis
fn flip(graph: &mut HashMap<i32, Node>) {
    for node in graph.values_mut() {
        node.x = -node.x
    }
}

// Displaces the whole graph by a set amount
fn displace(graph: &mut HashMap<i32, Node>, displacement: (i32, i32)) {
    for node in graph.values_mut() {
        node.x += displacement.0;
        node.y += displacement.1;
    }
}

// Finds a corner of the graph (found by a node having only 2 connections)
fn find_corner(graph: &HashMap<i32, Node>) -> Option<i32> {
    for node in graph.values() {
        if node.connections.len() == 2 {return Some(node.id);}
    }

    return None;
}