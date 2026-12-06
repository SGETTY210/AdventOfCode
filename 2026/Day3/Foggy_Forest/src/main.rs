use std::cmp::min;
use std::path::PathBuf;
use std::{env, fs};

struct Grid {
    rows: usize,
    cols: usize,
    data: Vec<char>,
}

impl Grid {
    fn new(grid: &[Vec<char>]) -> Self {
        Self {
            rows: grid.len(),
            cols: grid[0].len(),
            data: grid.concat(),
        }
    }

    fn get(&self, row: usize, col: usize) -> Option<char> {
        if row < self.rows && col < self.cols {
            Some(self.data[row * self.cols + col])
        } else {
            None
        }
    }
}

fn check_square(grid: &Grid, row: usize, col: usize, square_size: usize) -> bool {
    if grid.get(row, col) == Some('#')
        && grid.get(row + square_size, col) == Some('#')
        && grid.get(row, col + square_size) == Some('#')
        && grid.get(row + square_size, col + square_size) == Some('#')
    {
        true
    } else {
        false
    }
}

fn get_num_squares_in_grid(grid: &Grid) -> u32 {
    let mut squares = 0;

    // Check for a square but checking for a square of each possible size
    // for each upper left starting position of a square
    for r in 0..grid.rows {
        for c in 0..grid.cols {
            for ss in 1..min(grid.rows - r, grid.cols - c) {
                if check_square(grid, r, c, ss) {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn main() {
    // Get the input file path
    let file_path: PathBuf = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("test_data/test_1.txt"));

    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let grid = Grid::new(
        &contents
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.chars().collect())
            .collect::<Vec<Vec<char>>>(),
    );

    let squares = get_num_squares_in_grid(&grid);

    println!("Num Squares: {}", squares);
}
