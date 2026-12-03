use std::env;
use std::fs;
use std::ops::Sub;
use std::path::PathBuf;
use strum::EnumCount;

#[derive(Copy, Clone, EnumCount)]
enum WayPoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl WayPoint {
    pub fn new(p: &char) -> Result<Self, String> {
        match p {
            'r' => Ok(WayPoint::Red),
            'o' => Ok(WayPoint::Orange),
            'y' => Ok(WayPoint::Yellow),
            'g' => Ok(WayPoint::Green),
            'b' => Ok(WayPoint::Blue),
            'v' => Ok(WayPoint::Violet),
            _ => Err(format!("Bad Waypoint Parse")),
        }
    }
}

struct WayPointTravel {
    position: WayPoint,
    distance: u32,
}

impl WayPointTravel {
    pub fn new() -> Self {
        Self {
            position: WayPoint::Red,
            distance: 0,
        }
    }

    fn get_waypoint_distance(&self, wp: WayPoint) -> u32 {
        match (wp as i32) - (self.position as i32) {
            x if x < 0 => WayPoint::COUNT as u32 - x.unsigned_abs(),
            0 => WayPoint::COUNT as u32,
            x => x as u32,
        }
    }

    #[allow(dead_code)]
    fn get_waypoint_name(&self, wp: WayPoint) -> &str {
        match wp {
            WayPoint::Red => "Red",
            WayPoint::Orange => "Orange",
            WayPoint::Yellow => "Yellow",
            WayPoint::Green => "Green",
            WayPoint::Blue => "Blue,",
            WayPoint::Violet => "Violet",
        }
    }

    pub fn travel(&mut self, waypoint: WayPoint) {
        let distance = self.get_waypoint_distance(waypoint);
        self.distance += distance;

        println!(
            "Going from {} to {}.  d={} distance={}",
            self.get_waypoint_name(self.position),
            self.get_waypoint_name(waypoint),
            distance,
            self.distance
        );

        self.position = waypoint;
    }
}

fn get_waypoint_path_length(waypoints: &[char]) -> u32 {
    let mut wp_travel = WayPointTravel::new();

    for waypoint in waypoints {
        let p = WayPoint::new(waypoint).unwrap();
        wp_travel.travel(p);
    }

    wp_travel.distance
}

fn main() {
    // Get the input file path
    let file_path: PathBuf = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("test_data/test_input_1.txt"));

    // Read the contents from the input file
    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let waypoints: Vec<char> = contents.trim().chars().collect();

    let length = get_waypoint_path_length(&waypoints);

    println!("Path Length: {}", length);
}
