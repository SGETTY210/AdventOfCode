use std::path::PathBuf;
use std::{env, fs};

// This can be done much more efficiently in a single pass
// I was missing the magic of enumerate with give the char and the idx
fn check_printer_instruction_updated(instruction: &str, line: &str) -> bool {
    // Reformat instruction to either be Some(v) or None which is a wildcard
    let mut instruction_values: Vec<Option<char>> = instruction
        .chars()
        .map(|c| (c != '?').then_some(c))
        .collect();

    let n = instruction_values.len();

    for (idx, l) in line.chars().enumerate() {
        if l == '?' {
            continue;
        }

        // If its none then bind the value.  If its Some(v) then it needs to match l
        match instruction_values[idx % n] {
            None => instruction_values[idx % n] = Some(l),
            Some(v) if v != l => return false,
            _ => {}
        }
    }

    true
}

// First pretty inefficient attempt that does give the correct answer
fn check_printer_instruction(instruction: &str, line: &str) -> bool {
    //println!(
    //    "Checking instruction: {}   line: {}",
    //    instruction.to_string(),
    //    line
    //);

    // zips (i, l) pairs together from instruction and line and checks that they "soft" match
    // in that i and l are either the same or wildcard match
    if line
        .chars()
        .zip(instruction.chars().cycle())
        .all(|(l, i)| l == i || l == '?' || i == '?')
    {
        // It matches but with with the wildcard being allowed to change
        // Now need to make sure that the wildcard stayed consistent through the match

        // Get the position of all the wildcards in the instruction
        let inst_wildcards: Vec<usize> = instruction
            .chars()
            .enumerate()
            .filter_map(|(idx, c)| (c == '?').then_some(idx))
            .collect();

        // There are no wildcards in instruction so it was a good match after all
        if inst_wildcards.len() == 0 {
            return true;
        }

        // Check that each wildcard stayed consistent
        for wildcard in inst_wildcards {
            // For the wildcard get all the indicies that it would match with in line
            let indexes: Vec<usize> = (wildcard..=line.chars().count())
                .step_by(instruction.chars().count())
                .collect();

            //println!("indexes - {:?}", indexes);

            // Now get those characters from line
            let mut wildcards_chars: Vec<char> = indexes
                .iter()
                .filter_map(|&i| line.chars().nth(i))
                .collect();

            //println!("wildcards_chars - {:?}", wildcards_chars);

            // Check that the characters are unique or pure wildcard matches
            wildcards_chars.sort_unstable();
            wildcards_chars.dedup();
            wildcards_chars.retain(|&c| c != '?');

            // If the wildcard matched multiple characters in line then this wasn't really a match
            if wildcards_chars.len() > 1 {
                return false;
            }
        }

        // We didn't find a bad match so it was good after all
        return true;
    }

    false
}

fn get_printer_instruction_len(line: &str) -> usize {
    let len = line.chars().count();

    for i in 0..len {
        if check_printer_instruction_updated(&line[0..i + 1], &line) {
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

    let mut num_instructions_part1 = 0;

    for line in &lines {
        num_instructions_part1 += get_printer_instruction_len(&line);
    }

    let combinded = lines.concat();
    let num_instructions_part2 = get_printer_instruction_len(&combinded);

    println!("Num Instructions 1: {}", num_instructions_part1);
    println!("Num Instructions 2: {}", num_instructions_part2);
}
