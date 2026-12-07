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

    fn get_locations(&self) -> Vec<(usize, usize)> {
        let mut locations: Vec<(usize, usize)> = Vec::new();

        for r in 0..self.rows {
            for c in 0..self.cols {
                if self.get(r, c) == Some('#') {
                    locations.push((r, c));
                }
            }
        }

        locations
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

fn check_square_from_2_points(grid: &Grid, r1: usize, c1: usize, r2: usize, c2: usize) -> bool {
    let mut square = false;

    if grid.get(r1, c1) == Some('#') && grid.get(r2, c2) == Some('#') {
        let dx = c2 as isize - c1 as isize;
        let dy = r2 as isize - r1 as isize;

        let p3 = (r2 as isize - dx, c2 as isize + dy);
        let p4 = (r1 as isize - dx, c1 as isize + dy);

        if dx > 0
            && p3.0 >= 0
            && p3.1 >= 0
            && p4.0 >= 0
            && p4.1 >= 0
            && grid.get(p3.0 as usize, p3.1 as usize) == Some('#')
            && grid.get(p4.0 as usize, p4.1 as usize) == Some('#')
        {
            square = true;
        }

        // println!(
        //     "square:{}   ({},{}), ({}, {}), ({}, {}), ({}, {})",
        //     square, r1, c1, r2, c2, p3.0, p3.1, p4.0, p4.1
        // );
    }

    square
}

fn get_num_squares_in_grid_part_2(grid: &Grid) -> u32 {
    let mut squares = 0;
    let locations = grid.get_locations();

    for l1 in 0..locations.len() - 1 {
        for l2 in (l1 + 1)..locations.len() {
            if check_square_from_2_points(
                grid,
                locations[l1].0,
                locations[l1].1,
                locations[l2].0,
                locations[l2].1,
            ) {
                squares += 1;
            }
        }
    }

    squares
}

fn get_num_squares_in_grid_part_1(grid: &Grid) -> u32 {
    let mut squares = 0;
    let locations = grid.get_locations();

    // Check for a square but checking for a square of each possible size
    // for each upper left starting position of a square
    for (r, c) in locations {
        for ss in 1..min(grid.rows - r, grid.cols - c) {
            if check_square(grid, r, c, ss) {
                squares += 1;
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

    let squares_1 = get_num_squares_in_grid_part_1(&grid);
    let squares_2 = get_num_squares_in_grid_part_2(&grid);

    println!("Num Squares Part 1: {}", squares_1);
    println!("Num Squares Part 2: {}", squares_2);
}
