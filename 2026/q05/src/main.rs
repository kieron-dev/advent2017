use regex::Regex;
use std::{collections::HashSet, fs};

#[derive(Debug, PartialEq)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Oct,
    Bksp,
}

fn parse(s: &str) -> Button {
    let re_append: Regex = Regex::new(r"\[(\d)\]").expect("bad re");
    let re_mult: Regex = Regex::new(r"\[\*(\d)\]").expect("bad re");
    let re_div: Regex = Regex::new(r"\[/(\d)\]").expect("bad re");
    let re_replace: Regex = Regex::new(r"\[(\d)->(\d)\]").expect("bad re");
    let re_oct: Regex = Regex::new(r"oct").expect("bad re");
    let re_bksp: Regex = Regex::new(r"bksp").expect("bad re");

    if let Some(captures) = re_append.captures(s) {
        let n = captures[1].parse().expect("not a number");
        return Button::Append(n);
    }
    if let Some(captures) = re_mult.captures(s) {
        let n = captures[1].parse().expect("not a number");
        return Button::Multiply(n);
    }
    if let Some(captures) = re_div.captures(s) {
        let n = captures[1].parse().expect("not a number");
        return Button::Divide(n);
    }
    if let Some(captures) = re_replace.captures(s) {
        let n1 = captures[1].parse().expect("not a number");
        let n2 = captures[2].parse().expect("not a number");
        return Button::Replace(n1, n2);
    }
    if re_oct.is_match(s) {
        return Button::Oct;
    }
    if re_bksp.is_match(s) {
        return Button::Bksp;
    }
    panic!("not a recognised button");
}

fn apply(btn: &Button, val: i32) -> i32 {
    match btn {
        Button::Append(n) => 10 * val + n,
        Button::Multiply(n) => val * n,
        Button::Divide(n) => val / n,
        Button::Replace(n1, n2) => {
            if val == 0 && *n1 == 0 {
                return *n2;
            }
            let mut res = 0;
            let mut mult = 1;
            let mut val = val;
            while val > 0 {
                let mut digit = val % 10;
                if digit == *n1 {
                    digit = *n2;
                }
                res += mult * digit;
                val /= 10;
                mult *= 10;
            }
            res
        }
        Button::Oct => {
            let mut res = 0;
            let mut val = val;
            let mut mult = 1;
            while val > 0 {
                res += mult * (val % 8);
                val /= 8;
                mult *= 10;
            }
            res
        }
        Button::Bksp => val / 10,
    }
}

fn main() {
    let contents = fs::read_to_string("src/input").expect("file read error");

    let ops: Vec<Button> = contents.split_whitespace().map(parse).collect();

    let mut part_a_vals = HashSet::new();
    part_a_vals.insert(0);
    possibilities_a(&mut part_a_vals, 0, 3, &ops);
    let part_a: i32 = part_a_vals.iter().sum();
    println!("part a: {}", part_a);

    let part_b: i32 = possibilities_b(&ops).iter().sum();
    println!("part b: {}", part_b);
}

fn possibilities_a(
    cur_possibilities: &mut HashSet<i32>,
    depth: i32,
    max_depth: i32,
    ops: &Vec<Button>,
) {
    if depth == max_depth {
        return;
    }

    for v in cur_possibilities.clone().iter() {
        for op in ops {
            let n = apply(op, *v);
            cur_possibilities.insert(n);
        }
    }

    possibilities_a(cur_possibilities, depth + 1, max_depth, ops);
}

fn possibilities_b(ops: &Vec<Button>) -> HashSet<i32> {
    let mut new_vals = HashSet::from([0]);
    let mut res = new_vals.clone();

    while !new_vals.is_empty() {
        let mut acc = HashSet::new();
        for v in new_vals.clone().iter() {
            for op in ops {
                let n = apply(op, *v);
                if n > 9999 {
                    continue;
                }
                if res.insert(n) {
                    acc.insert(n);
                }
            }
        }
        new_vals = acc;
    }
    res
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

    use crate::{
        Button::{self},
        apply, parse, possibilities_a, possibilities_b,
    };

    #[test]
    fn test_parse() {
        [
            (&"[7]", Button::Append(7)),
            (&"[*8]", Button::Multiply(8)),
            (&"[/2]", Button::Divide(2)),
            (&"[3->8]", Button::Replace(3, 8)),
            (&"oct", Button::Oct),
            (&"bksp", Button::Bksp),
        ]
        .iter()
        .for_each(|(s, expected)| {
            assert_eq!(parse(s), *expected);
        });
    }

    #[test]
    fn test_apply() {
        // [0->9] [5] [1->9] [oct] [*7] [bksp] [7] [*9] [/3]

        [
            (123, Button::Append(7), 1237),
            (3, Button::Multiply(8), 24),
            (30, Button::Divide(7), 4),
            (13453, Button::Replace(3, 4), 14454),
            (0, Button::Replace(0, 8), 8),
            (10, Button::Oct, 12),
            (9, Button::Oct, 11),
            (1324, Button::Bksp, 132),
            (0, Button::Bksp, 0),
        ]
        .iter()
        .for_each(|(val, btn, expected)| {
            assert_eq!(apply(btn, *val), *expected);
        })
    }

    #[test]
    fn test_possibilites_a() {
        let ops: Vec<Button> = "[9] [*9] [/2] [1->9] [oct] [bksp]"
            .split_whitespace()
            .map(parse)
            .collect();

        let mut vals = HashSet::new();
        vals.insert(0);
        possibilities_a(&mut vals, 0, 3, &ops);
        assert_eq!(
            vals,
            HashSet::from([
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ])
        );
        let sum: i32 = vals.iter().sum();
        assert_eq!(sum, 4268);
    }

    #[test]
    fn test_possibilites_b() {
        let ops: Vec<Button> = "[9] [*9] [/2] [1->9] [oct] [bksp]"
            .split_whitespace()
            .map(parse)
            .collect();

        let vals = possibilities_b(&ops);
        let sum: i32 = vals.iter().sum();
        assert_eq!(sum, 35332647);
    }
}
