use std::{collections::HashMap, fs};

fn main() {
    let contents = fs::read_to_string("./src/input.txt").expect("failed to read file");

    let mut h = HashMap::new();
    for n in contents.split_terminator("\n") {
        let n: i32 = n.parse().expect("not a number string");
        *h.entry(n).or_insert(0) += 1
    }

    let mut pairs: Vec<_> = h.iter().collect();
    pairs.sort_by_key(|p| p.1);

    let mut max_prod = 1;
    let mut min_prod = 1;
    (0..3).for_each(|i| {
        max_prod *= pairs[pairs.len() - i - 1].0;
        min_prod *= pairs[i].0;
    });

    println!("part A is {max_prod}, part B is {min_prod}");
}
