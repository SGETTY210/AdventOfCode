use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

fn dusty_main() {
    // Get the input file path
    let file_path: PathBuf = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("test_data/test_input.txt"));

    // Read the contents from the input file
    let contents = fs::read_to_string(file_path).expect("Could not read file");
    let nums: Vec<i32> = contents
        .lines()
        .map(|line| line.trim().parse().expect("not a number"))
        .collect();

    // Count the occurrences of each number
    let mut count_map = HashMap::new();
    for num in &nums {
        *count_map.entry(num).or_insert(0) += 1;
    }

    // Get the three keys with the biggest values in the count_map
    let mut item1 = (0, 0);
    let mut item2 = (0, 0);
    let mut item3 = (0, 0);

    for (key, value) in count_map {
        if value > item1.1 {
            item3 = item2;
            item2 = item1;
            item1 = (*key, value);
        } else if value > item2.1 {
            item3 = item2;
            item2 = (*key, value);
        } else if value > item3.1 {
            item3 = (*key, value);
        }
    }

    // println!("{:?}", nums);
    println!("Item1  : {}", item1.0);
    println!("Item2  : {}", item2.0);
    println!("Item3  : {}", item3.0);
    println!("Product: {}", item1.0 * item2.0 * item3.0);
}

fn main() {
    dusty_main();
}
