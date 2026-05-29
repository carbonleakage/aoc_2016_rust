use std::fs::read_to_string;

pub fn read_data(day: u8) -> String {
    let filename = format!("inputs/day{day}.txt");
    read_to_string(filename).expect("Unable to read {filename} file!")
}
