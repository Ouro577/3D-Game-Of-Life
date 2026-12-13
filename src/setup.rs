use crate::questions;
use crate::utilities;
use crate::world::{self, Rule, World};

pub fn greetUser() {
    utilities::clear();
    println!("Welcome to \x1b[1;31mGame of Life in 3d\x1b[0m");
    utilities::pause("Press \x1b[1;31mEnter to start\x1b[0m the simulation: ");
}

pub fn setup() -> World {
    greetUser();
    let answers = questions::askQuestions(questions::buildQuestions());

    let x: i32 = answers[0].parse().unwrap();
    let y: i32 = answers[1].parse().unwrap();
    let z: i32 = answers[2].parse().unwrap();

    let aliveColor: String = answers[3].clone();
    let backgroundColor: String = answers[4].clone();

    let digits: Vec<i32> = answers[5]
        .chars()
        .map(|c| c.to_digit(10).unwrap() as i32)
        .collect();

    let rules = Rule {
        survival: [digits[0], digits[1]],
        birth: [digits[2], digits[3]],
    };

    let borderColor = world::borderColor(&aliveColor, &backgroundColor);

    let mut world = World::new(
        rules,
        [(-x, -y, -z), (x, y, z)],
        aliveColor,
        backgroundColor,
        borderColor,
    );
    world.fillStart(&answers[6], &answers[5]);
    world.outlines = answers[7] == "On";
    world
}
