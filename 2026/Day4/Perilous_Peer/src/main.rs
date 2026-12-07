use std::path::PathBuf;
use std::{env, fs};

fn get_printer_instruction_len(line: &str) -> u32 {
    0
}

fn get_num_printer_instructions(lines: &[String]) -> u32 {
    let mut num_instructions = 0;

    for line in lines {
        num_instructions += get_printer_instruction_len(line);
    }

    num_instructions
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

    let num_instructions = get_num_printer_instructions(&lines);

    println!("Num Instructions: {}", num_instructions);
}
