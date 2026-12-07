use std::path::PathBuf;
use std::{env, fs};

fn check_printer_instruction(instruction: &str, line: &str) -> bool {
    // Working with str is weird in rust.  This is AI assisted, but reminds me a lot of numpy

    //println!(
    //    "Checking instruction: {}   line: {}",
    //    instruction.to_string(),
    //    line
    //);

    if line
        .chars()
        .zip(instruction.chars().cycle())
        .all(|(l, i)| l == i || l == '?' || i == '?')
    {
        // It matches but with with the wildcard being allowed to change
        // Now need to make sure that the wildcard stayed consistent through the match
        let inst_wildcards: Vec<usize> = instruction
            .chars()
            .enumerate()
            .filter_map(|(idx, c)| (c == '?').then_some(idx))
            .collect();

        // There are no wildcards in instruction so it was a good match after all
        if inst_wildcards.len() == 0 {
            return true;
        }

        for wildcard in inst_wildcards {
            let indexes: Vec<usize> = (wildcard..=line.chars().count())
                .step_by(instruction.chars().count())
                .collect();

            //println!("indexes - {:?}", indexes);

            let mut wildcards_chars: Vec<char> = indexes
                .iter()
                .filter_map(|&i| line.chars().nth(i))
                .collect();

            //println!("wildcards_chars - {:?}", wildcards_chars);

            wildcards_chars.sort_unstable();
            wildcards_chars.dedup();
            wildcards_chars.retain(|&c| c != '?');

            if wildcards_chars.len() > 1 {
                return false;
            }
        }

        return true;
    }

    false
}

fn get_printer_instruction_len(line: &str) -> usize {
    let len = line.chars().count();

    for i in 0..len {
        if check_printer_instruction(&line[0..i + 1], &line) {
            //println!("Found a match of size {}", i + 1);
            return i + 1;
        }
    }

    len
}

fn main() {
    let file_path: PathBuf = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("test_data/test.txt"));

    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let lines: Vec<String> = contents
        .lines()
        .map(|line| line.trim().to_string())
        .collect();

    let mut num_instructions = 0;

    for line in lines {
        num_instructions += get_printer_instruction_len(&line);
    }

    println!("Num Instructions: {}", num_instructions);
}
