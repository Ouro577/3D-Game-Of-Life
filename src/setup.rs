use crate::utilities;

pub fn greetUser() {
    utilities::clear();
    println!("Welcome to \x1b[1;31mGame of Life in 3d\x1b[0m");
    utilities::pause("Press \x1b[1;31mEnter to start\x1b[0m the simulation: ");
}

pub fn setup() {
    greetUser();
}
