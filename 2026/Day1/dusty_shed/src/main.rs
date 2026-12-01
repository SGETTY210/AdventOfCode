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

    // While this is a small map where it would make a lot of sense to collect all the (K,V)
    // in a vector, and then sort to get the three biggest and smallest we're going to not take the
    // extra space / time assuming this could be a very very large map. I mean the elves do supply
    // the entire world with presents....

    // Get the three keys with the biggest values in the count_map
    let mut big1 = (0, 0);
    let mut big2 = (0, 0);
    let mut big3 = (0, 0);

    // Part 2 also collect the three smallest
    let mut small1 = (0, i32::MAX);
    let mut small2 = (0, i32::MAX);
    let mut small3 = (0, i32::MAX);

    for (key, value) in count_map {
        if value > big1.1 {
            big3 = big2;
            big2 = big1;
            big1 = (*key, value);
        } else if value > big2.1 {
            big3 = big2;
            big2 = (*key, value);
        } else if value > big3.1 {
            big3 = (*key, value);
        }

        if value < small1.1 {
            small3 = small2;
            small2 = small1;
            small1 = (*key, value);
        } else if value < small2.1 {
            small3 = small2;
            small2 = (*key, value);
        } else if value < small3.1 {
            small3 = (*key, value);
        }
    }

    // println!("{:?}", nums);
    println!("big1  : {}", big1.0);
    println!("big2  : {}", big2.0);
    println!("big3  : {}", big3.0);
    println!("Big Product: {}", big1.0 * big2.0 * big3.0);

    println!("small1   : {}", small1.0);
    println!("small2   : {}", small2.0);
    println!("small3   : {}", small3.0);
    println!("Small Product: {}", small1.0 * small2.0 * small3.0)
}

fn main() {
    dusty_main();
}
