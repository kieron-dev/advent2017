use std::{collections::HashSet, fs};

fn main() {
    let contents = fs::read_to_string("src/input").expect("failed to open file");
    let mut res = 0;
    for l in contents.lines() {
        res += min_repeat(l);
    }
    println!("part a: {}", res);

    let long = contents.replace('\n', "");
    println!("part b: {}", min_repeat(&long))
}

fn min_repeat(s: &str) -> i32 {
    'outer: for n in 1..=s.len() {
        for j in 0..n {
            let mut char_set = HashSet::new();
            s.chars().enumerate().for_each(|(i, c)| {
                if i % n == j {
                    char_set.insert(c);
                }
            });
            if char_set.len() == 1 || (char_set.len() == 2 && char_set.contains(&'?')) {
                continue;
            }
            continue 'outer;
        }
        return n as i32;
    }
    -1
}

#[cfg(test)]
mod test {
    use std::collections::HashMap;

    use crate::min_repeat;

    #[test]
    fn test_min_repeat() {
        for (s, expected) in HashMap::from([
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
        ]) {
            assert_eq!(min_repeat(s), expected);
        }
    }
}
