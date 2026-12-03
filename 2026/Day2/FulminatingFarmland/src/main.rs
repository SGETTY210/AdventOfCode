use std::env;
use std::fs;
use std::path::PathBuf;
use strum::EnumCount;

struct WayPointCount {
    red: u32,
    orange: u32,
    yellow: u32,
    green: u32,
    blue: u32,
    violet: u32,
}

impl WayPointCount {
    pub fn new() -> Self {
        Self {
            red: 0,
            orange: 0,
            yellow: 0,
            green: 0,
            blue: 0,
            violet: 0,
        }
    }
}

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

    pub fn get_distance(wp1: Self, wp2: Self) -> u32 {
        match (wp2 as i32) - (wp1 as i32) {
            x if x < 0 => WayPoint::COUNT as u32 - x.unsigned_abs(),
            0 => WayPoint::COUNT as u32,
            x => x as u32,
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
        let distance = WayPoint::get_distance(self.position, waypoint);
        self.distance += distance;

        // println!(
        //     "Going from {} to {}.  d={} distance={}",
        //     self.get_waypoint_name(self.position),
        //     self.get_waypoint_name(waypoint),
        //     distance,
        //     self.distance
        // );

        self.position = waypoint;
    }
}

fn get_waypoint_travel_length(wp_travel: &mut WayPointTravel, waypoints: &[char]) -> u32 {
    for waypoint in waypoints {
        let p = WayPoint::new(waypoint).unwrap();
        wp_travel.travel(p);
    }
    wp_travel.distance
}

fn get_next_furthest_waypoint(waypoint: WayPoint, wp_count: &WayPointCount) -> WayPoint {
    let mut best_dist = 0;
    let mut best_next = WayPoint::Red;

    let mut check_best = |wp: WayPoint, count: u32| {
        if count > 0 {
            let d = WayPoint::get_distance(waypoint, wp);
            if d > best_dist {
                best_dist = d;
                best_next = wp;
            }
        }
    };

    check_best(WayPoint::Red, wp_count.red);
    check_best(WayPoint::Orange, wp_count.orange);
    check_best(WayPoint::Yellow, wp_count.yellow);
    check_best(WayPoint::Green, wp_count.green);
    check_best(WayPoint::Blue, wp_count.blue);
    check_best(WayPoint::Violet, wp_count.violet);

    best_next
}

fn rearrange_waypoints(waypoints: &[char]) -> Vec<char> {
    let mut updated_wp: Vec<char> = Vec::with_capacity(waypoints.len());
    let mut wp_count: WayPointCount = WayPointCount::new();

    for wp in waypoints {
        match wp {
            'r' => wp_count.red += 1,
            'o' => wp_count.orange += 1,
            'y' => wp_count.yellow += 1,
            'g' => wp_count.green += 1,
            'b' => wp_count.blue += 1,
            'v' => wp_count.violet += 1,
            _ => {}
        }
    }

    let mut curr_pos = WayPoint::Red;

    while wp_count.red > 0
        || wp_count.orange > 0
        || wp_count.yellow > 0
        || wp_count.green > 0
        || wp_count.blue > 0
        || wp_count.violet > 0
    {
        let count;
        let character;

        match get_next_furthest_waypoint(curr_pos, &wp_count) {
            WayPoint::Red => {
                count = wp_count.red;
                character = 'r';
                curr_pos = WayPoint::Red;
                wp_count.red = 0;
            }
            WayPoint::Orange => {
                count = wp_count.orange;
                character = 'o';
                curr_pos = WayPoint::Orange;
                wp_count.orange = 0;
            }
            WayPoint::Yellow => {
                count = wp_count.yellow;
                character = 'y';
                curr_pos = WayPoint::Yellow;
                wp_count.yellow = 0;
            }
            WayPoint::Green => {
                count = wp_count.green;
                character = 'g';
                curr_pos = WayPoint::Green;
                wp_count.green = 0;
            }
            WayPoint::Blue => {
                count = wp_count.blue;
                character = 'b';
                curr_pos = WayPoint::Blue;
                wp_count.blue = 0;
            }
            WayPoint::Violet => {
                count = wp_count.violet;
                character = 'v';
                curr_pos = WayPoint::Violet;
                wp_count.violet = 0;
            }
        }
        for _ in 0..count {
            updated_wp.push(character);
        }
    }

    updated_wp
}

fn get_waypoint_path_length(waypoints: &[char], rearrange: bool) -> u32 {
    let mut wp_travel = WayPointTravel::new();

    if rearrange {
        get_waypoint_travel_length(&mut wp_travel, &rearrange_waypoints(waypoints))
    } else {
        get_waypoint_travel_length(&mut wp_travel, waypoints)
    }
}

fn main() {
    // Get the input file path
    let file_path: PathBuf = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("test_data/test_input_1.txt"));

    let rearrange: bool = env::args().skip(1).any(|arg| arg == "-r");

    // Read the contents from the input file
    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let waypoints: Vec<char> = contents.trim().chars().collect();

    let length = get_waypoint_path_length(&waypoints, rearrange);

    println!("Path Length: {}", length);
}
