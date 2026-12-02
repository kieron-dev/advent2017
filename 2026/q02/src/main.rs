use std::{collections::HashMap, fs};

fn main() {
    let program = fs::read_to_string("src/input.txt").expect("error reading file");
    let mut vals: HashMap<char, i32> = HashMap::new();
    for (i, c) in String::from("roygbv").chars().enumerate() {
        vals.insert(c, i as i32);
    }
    let mut program = program.trim().chars().collect();
    let res_a = run_program(&program, &vals);
    println!("part a: {res_a}");

    // we need to sort descending in order rvbgyo
    let mut vals_copy = vals.clone();
    if let Some(entry) = vals_copy.get_mut(&'r') {
        *entry = 6;
    }
    program.sort_by(|a, b| vals_copy[b].cmp(&vals_copy[a]));

    let res_b = run_program(&program, &vals);
    println!("part b: {res_b}");
}

fn run_program(program: &Vec<char>, vals: &HashMap<char, i32>) -> i32 {
    let mut cur = 0;
    let mut res = 0;
    for next in program {
        let mut val = vals[next];
        if val <= cur {
            val += 6;
        }
        res += val - cur;
        cur = val % 6;
    }
    res
}
