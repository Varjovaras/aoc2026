use std::{collections::HashMap, fs};

fn main() {
    let contents = read_text_file();
    let vec: Vec<&str> = contents.lines().collect();
    let mut map = HashMap::new();
    for line in vec {
        let parsed_line = line.parse::<i32>().ok().unwrap();

        match map.get(&parsed_line) {
            Some(value) => {
                map.insert(parsed_line, value + 1);
            }
            None => {
                map.insert(parsed_line, 1);
            }
        }
    }

    let mut vector_of_hashmap: Vec<(usize, &i32)> = vec![];

    //value as 0 and key as 1 so it gets sorted by the value
    for key in &map {
        vector_of_hashmap.push((*key.1, key.0));
    }

    vector_of_hashmap.sort();
    // ali.reverse(); //part1 uncomments this for the right answer

    let multiplied = vector_of_hashmap[0].1 * vector_of_hashmap[1].1 * vector_of_hashmap[2].1;
    println!("{multiplied}");
}

pub fn read_text_file() -> String {
    let file_path = &String::from("input.txt");
    fs::read_to_string(file_path).expect("Should have been able to read the file")
}
