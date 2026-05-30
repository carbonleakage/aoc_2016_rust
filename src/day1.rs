use crate::helper_utils;

#[derive(Debug)]
enum DirectionofMovement {
    PositiveX,
    PositiveY,
    NegativeX,
    NegativeY,
}

#[derive(Debug)]
enum DirectionChange {
    Left,
    Right,
}

#[derive(Debug)]
struct LocationandDirection {
    x: i64,
    y: i64,
    direction_movement: DirectionofMovement,
    visited_locations: Vec<(i64, i64)>,
    is_any_location_visited_twice: bool,
}

impl LocationandDirection {
    pub fn new() -> Self {
        let mut visited_locations = Vec::new();
        visited_locations.push((0, 0));
        Self {
            x: 0,
            y: 0,
            direction_movement: DirectionofMovement::PositiveY,
            visited_locations,
            is_any_location_visited_twice: false,
        }
    }
    fn set_next_direction(&mut self, direction_change: DirectionChange) {
        self.direction_movement = match direction_change {
            DirectionChange::Left => match self.direction_movement {
                DirectionofMovement::PositiveX => DirectionofMovement::PositiveY,
                DirectionofMovement::PositiveY => DirectionofMovement::NegativeX,
                DirectionofMovement::NegativeX => DirectionofMovement::NegativeY,
                DirectionofMovement::NegativeY => DirectionofMovement::PositiveX,
            },
            DirectionChange::Right => match self.direction_movement {
                DirectionofMovement::PositiveX => DirectionofMovement::NegativeY,
                DirectionofMovement::PositiveY => DirectionofMovement::PositiveX,
                DirectionofMovement::NegativeX => DirectionofMovement::PositiveY,
                DirectionofMovement::NegativeY => DirectionofMovement::NegativeX,
            },
        }
    }

    fn record_location(&mut self) {
        if self.visited_locations.contains(&(self.x, self.y)) & !self.is_any_location_visited_twice
        {
            println!(
                "Location revisited second time at distance {}",
                self.get_distance(&LocationandDirection::new())
            );
            self.is_any_location_visited_twice = true;
        } else {
            self.visited_locations.push((self.x, self.y));
        }
    }

    fn make_move(&mut self, distance: u32) {
        let distance: i64 = distance.into();
        match self.direction_movement {
            DirectionofMovement::PositiveY => {
                for _ in 0..distance {
                    self.y += 1;
                    self.record_location();
                }
            }
            DirectionofMovement::PositiveX => {
                for _ in 0..distance {
                    self.x += 1;
                    self.record_location();
                }
            }
            DirectionofMovement::NegativeX => {
                for _ in 0..distance {
                    self.x -= 1;
                    self.record_location();
                }
            }
            DirectionofMovement::NegativeY => {
                for _ in 0..distance {
                    self.y -= 1;
                    self.record_location();
                }
            }
        };
    }
    pub fn move_to_next_location(&mut self, move_instruction: &str) {
        let (move_direction, distance) = move_instruction.split_at(1);
        let move_direction = match move_direction {
            "R" => DirectionChange::Right,
            "L" => DirectionChange::Left,
            _ => panic!("Move direction {move_direction} not recognized!"),
        };
        let distance = distance
            .parse()
            .expect("Distance must be provided as numerical value");
        self.set_next_direction(move_direction);
        self.make_move(distance);
    }
    fn get_distance(&self, other: &LocationandDirection) -> u64 {
        self.y.abs_diff(other.y) + self.x.abs_diff(other.x)
    }
}

pub fn run_day1() {
    println!("--------------------- Day 1 ---------------------");
    let contents = helper_utils::read_data(1);
    // let contents = String::from("R8, R4, R4, R8");
    let instructions = contents.trim().split(',');
    let initial_location = LocationandDirection::new();
    let mut final_location = LocationandDirection::new();
    for instruction in instructions {
        final_location.move_to_next_location(instruction.trim());
    }
    println!(
        "Distance moved is {}",
        final_location.get_distance(&initial_location)
    );
}
