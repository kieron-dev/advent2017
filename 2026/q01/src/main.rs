use std::{collections::HashMap, fs};

fn main() {
    let contents = fs::read_to_string("./src/input.txt").expect("failed to read file");

    let mut h = HashMap::new();
    for n in contents.trim().split('\n') {
        let n: i32 = n.parse().expect("not a number string");
        h.entry(n).and_modify(|i| *i += 1).or_insert(1);
    }

    let mut v: Vec<i32> = Vec::new();
    for _ in 0..3 {
        let hc = h.clone();
        let i1 = hc.iter().min_by_key(|x| x.1).expect("no max");
        h.remove(i1.0);
        v.push(*i1.0);
    }
    println!("{}", v[0] * v[1] * v[2]);
}
