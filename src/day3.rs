use crate::helper_utils;

struct Triangle {
    side1: u32,
    side2: u32,
    side3: u32,
}

impl Triangle {
    fn new(raw_data: String) -> Self {
        let triangle_data = raw_data.trim().split_whitespace();
        //dbg!(&triangle_data);
        let mut sides = Vec::new();

        for side in triangle_data {
            let side: u32 = side
                .trim()
                .parse()
                .unwrap_or_else(|i| panic!("Unable to parse given side {side} {i}"));
            sides.push(side);
        }

        let side1 = sides
            .get(0)
            .expect("First side not available in {triangle_data}");
        let side2 = sides
            .get(1)
            .expect("Second side not available in {triangle_data}");
        let side3 = sides
            .get(2)
            .expect("Third side not available in {triangle_data}");

        Self {
            side1: *side1,
            side2: *side2,
            side3: *side3,
        }
    }

    fn is_valid_triangle(&self) -> bool {
        ((self.side1 + self.side2) > self.side3)
            & ((self.side1 + self.side3) > self.side2)
            & ((self.side3 + self.side2) > self.side1)
    }
}

fn part1(contents: &String) {
    let triangles_data = contents.trim().split("\n");
    let mut valid_triangles = 0;
    for triangle_data in triangles_data {
        let triangle = Triangle::new(triangle_data.into());
        if triangle.is_valid_triangle() {
            valid_triangles += 1;
        }
    }
    println!("Day 3, part 1 solution is {valid_triangles}");
}

fn part2(contents: &String) {
    let triangles_data: Vec<&str> = contents.trim().split("\n").collect();
    let data_length = triangles_data.len();
    let mut idx = 0;
    let mut valid_triangles = 0;
    while idx < data_length {
        let row1 = triangles_data.get(idx).expect("Data not found");
        let row2 = triangles_data.get(idx + 1).expect("Data not found");
        let row3 = triangles_data.get(idx + 2).expect("Data not found");
        let row1: Vec<&str> = row1.split_whitespace().collect();
        let row2: Vec<&str> = row2.split_whitespace().collect();
        let row3: Vec<&str> = row3.split_whitespace().collect();
        let triangle1 = format!(
            "{} {} {}",
            *row1.get(0).expect("Side dimension not found"),
            row2.get(0).expect("Side dimension not found").to_owned(),
            row3.get(0).expect("Side dimension not found").to_owned()
        );
        let triangle2 = format!(
            "{} {} {}",
            *row1.get(1).expect("Side dimension not found"),
            row2.get(1).expect("Side dimension not found").to_owned(),
            row3.get(1).expect("Side dimension not found").to_owned()
        );
        let triangle3 = format!(
            "{} {} {}",
            *row1.get(2).expect("Side dimension not found"),
            row2.get(2).expect("Side dimension not found").to_owned(),
            row3.get(2).expect("Side dimension not found").to_owned()
        );
        if Triangle::new(triangle1.into()).is_valid_triangle() {
            valid_triangles += 1;
        };
        if Triangle::new(triangle2.into()).is_valid_triangle() {
            valid_triangles += 1;
        };
        if Triangle::new(triangle3.into()).is_valid_triangle() {
            valid_triangles += 1;
        };
        idx += 3;
    }

    println!("Day 3, part 2 solution is {valid_triangles}");
}

pub fn run_day3() {
    println!("--------------------- Day 3 ---------------------");
    let contents = helper_utils::read_data(3);
    part1(&contents);
    part2(&contents);
}
