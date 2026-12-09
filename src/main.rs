use std::{collections::HashMap, fs, ops::Index, panic};

fn main() {
    let contents = read_text_file();
    let vec: Vec<&str> = contents.lines().collect();
    let mut map = HashMap::new();
    for line in vec {
        let moee = line.parse::<i32>().ok().unwrap();

        match map.get(&moee) {
            Some(ali) => {
                map.insert(moee, ali + 1);
            }
            None => {
                map.insert(moee, 1);
            }
        }
    }

    let mut ali: Vec<(usize, &i32)> = vec![];

    for key in &map {
        ali.push((*key.1, key.0));
    }

    ali.sort();
    // ali.reverse();

    let three_biggest = (map.get(ali[0].1), map.get(ali[1].1), map.get(ali[2].1));
    let moee = *ali[0].1 * *ali[1].1 * *ali[2].1;
    dbg!(ali);
    dbg!(three_biggest);
    dbg!(moee);
}

pub fn read_text_file() -> String {
    let file_path = &String::from("input.txt");
    fs::read_to_string(file_path).expect("Should have been able to read the file")
}

// let vec_tuples: Vec<(i32, i32)> = vec
//     .iter()
//     .filter_map(|s| {
//         let parts: Vec<&str> = s.split_whitespace().collect();
//         if parts.len() >= 2 {
//             Some((parts[0].parse().ok()?, parts[1].parse().ok()?))
//         } else {
//             None
//         }
//     })
//     .collect();
