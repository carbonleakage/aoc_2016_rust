use std::collections::HashMap;

use crate::helper_utils;

#[derive(PartialEq, Eq, Hash)]
enum Instruction {
    U,
    L,
    R,
    D,
}

struct KeyPad {
    location_connections: HashMap<char, HashMap<Instruction, char>>,
    current_number: char,
    secret_key: String,
}

impl KeyPad {
    fn new_part1() -> Self {
        let mut location_connections = HashMap::new();

        location_connections.insert(
            '1',
            HashMap::from([(Instruction::R, '2'), (Instruction::D, '4')]),
        );
        location_connections.insert(
            '2',
            HashMap::from([
                (Instruction::R, '3'),
                (Instruction::D, '5'),
                (Instruction::L, '1'),
            ]),
        );
        location_connections.insert(
            '3',
            HashMap::from([(Instruction::L, '2'), (Instruction::D, '6')]),
        );
        location_connections.insert(
            '4',
            HashMap::from([
                (Instruction::U, '1'),
                (Instruction::D, '7'),
                (Instruction::R, '5'),
            ]),
        );
        location_connections.insert(
            '5',
            HashMap::from([
                (Instruction::R, '6'),
                (Instruction::D, '8'),
                (Instruction::L, '4'),
                (Instruction::U, '2'),
            ]),
        );
        location_connections.insert(
            '6',
            HashMap::from([
                (Instruction::L, '5'),
                (Instruction::D, '9'),
                (Instruction::U, '3'),
            ]),
        );
        location_connections.insert(
            '7',
            HashMap::from([(Instruction::U, '4'), (Instruction::R, '8')]),
        );
        location_connections.insert(
            '8',
            HashMap::from([
                (Instruction::U, '5'),
                (Instruction::R, '9'),
                (Instruction::L, '7'),
            ]),
        );
        location_connections.insert(
            '9',
            HashMap::from([(Instruction::U, '6'), (Instruction::L, '8')]),
        );

        Self {
            location_connections,
            current_number: '5',
            secret_key: String::new(),
        }
    }

    fn new_part2() -> Self {
        let mut location_connections = HashMap::new();

        location_connections.insert('1', HashMap::from([(Instruction::D, '3')]));
        location_connections.insert(
            '2',
            HashMap::from([(Instruction::R, '3'), (Instruction::D, '6')]),
        );
        location_connections.insert(
            '3',
            HashMap::from([
                (Instruction::R, '4'),
                (Instruction::D, '7'),
                (Instruction::U, '1'),
                (Instruction::L, '2'),
            ]),
        );
        location_connections.insert(
            '4',
            HashMap::from([(Instruction::L, '3'), (Instruction::D, '8')]),
        );
        location_connections.insert('5', HashMap::from([(Instruction::R, '6')]));
        location_connections.insert(
            '6',
            HashMap::from([
                (Instruction::R, '7'),
                (Instruction::D, 'A'),
                (Instruction::U, '2'),
                (Instruction::L, '5'),
            ]),
        );
        location_connections.insert(
            '7',
            HashMap::from([
                (Instruction::R, '8'),
                (Instruction::D, 'B'),
                (Instruction::U, '3'),
                (Instruction::L, '6'),
            ]),
        );
        location_connections.insert(
            '8',
            HashMap::from([
                (Instruction::R, '9'),
                (Instruction::D, 'C'),
                (Instruction::U, '4'),
                (Instruction::L, '7'),
            ]),
        );
        location_connections.insert('9', HashMap::from([(Instruction::L, '8')]));
        location_connections.insert(
            'A',
            HashMap::from([(Instruction::R, 'B'), (Instruction::U, '6')]),
        );
        location_connections.insert(
            'B',
            HashMap::from([
                (Instruction::R, 'C'),
                (Instruction::D, 'D'),
                (Instruction::U, '7'),
                (Instruction::L, 'A'),
            ]),
        );
        location_connections.insert(
            'C',
            HashMap::from([(Instruction::U, '8'), (Instruction::L, 'B')]),
        );
        location_connections.insert('D', HashMap::from([(Instruction::U, 'B')]));

        Self {
            location_connections,
            current_number: '5',
            secret_key: String::new(),
        }
    }

    fn get_next_location(&self, move_instruction: Instruction) -> Option<char> {
        let next_options = self
            .location_connections
            .get(&self.current_number)
            .expect("Unable to find mapping for number {self.current_number}");
        match move_instruction {
            Instruction::U => next_options.get(&Instruction::U).cloned(),
            Instruction::R => next_options.get(&Instruction::R).cloned(),
            Instruction::D => next_options.get(&Instruction::D).cloned(),
            Instruction::L => next_options.get(&Instruction::L).cloned(),
        }
    }
    fn make_move(&mut self, move_instruction: char) {
        let next_number = match move_instruction {
            'U' => &self.get_next_location(Instruction::U),
            'L' => &self.get_next_location(Instruction::L),
            'R' => &self.get_next_location(Instruction::R),
            'D' => &self.get_next_location(Instruction::D),
            _ => panic!("Unexpected move instruction {move_instruction} received!"),
        };

        if let Some(next_number) = next_number {
            self.current_number = *next_number;
        };
    }
    fn add_to_secret_key(&mut self) {
        self.secret_key.push(self.current_number)
    }
}
pub fn run_day2() {
    println!("--------------------- Day 2 ---------------------");
    let contents = helper_utils::read_data(2);
    //let contents = String::from("ULL\nRRDDD\nLURDL\nUUUUD");
    let mut keypad_day1 = KeyPad::new_part1();
    let mut keypad_day2 = KeyPad::new_part2();
    let instructions = contents.trim().split("\n");
    for instruction_line in instructions {
        for instruction in instruction_line.chars() {
            keypad_day1.make_move(instruction);
            keypad_day2.make_move(instruction);
        }
        keypad_day1.add_to_secret_key();
        keypad_day2.add_to_secret_key();
    }
    println!("Day 2, part 1 solution is {:?}", keypad_day1.secret_key);
    println!("Day 2, part 2 solution is {:?}", keypad_day2.secret_key);
}
