#![allow(warnings)]
#![allow(non_snake_case)]

use opentui_rust::{Renderer, RendererOptions, Rgba, Style};

// all my comments are for reviewers :)

mod utilities;
// utilities::clear()
// utilities::textLoading(repeats: u32, text: &str, spinner: u32)
// utilities::getString(prompt: &str) -> String
// utilities::getNumber(prompt: &str, default: i32) -> i32
// utilities::pause(prompt: &str)
// utilities::parseCell(text: &str) -> Result<Cell, String>
// utilities::yesNo(prompt: &str, default: &char) -> bool
// utilities::askQuestion(question: &str, header: &str, default: i32, max: i32) -> i32

mod world;
// world::Cell    type (i32, i32, i32)
// world::Rule { birth: [i32; 2], survival: [i32; 2] }
// world::World::new(rules, dimensions: [Cell; 2], aliveColor, backgroundColor, borderColor) -> World
//   .inBounds(&Cell) -> bool
//   .flipCell(Cell) -> Result<(), String>
//   .index(&Cell) -> usize
//   .step()
// Fields: offsets, width, height, depth, rules, dimensions,
//         aliveColor, backgroundColor, aliveCells, renderedCells, borderColor

fn setup() {
    utilities::clear();
    println!("Welcome to \x1b[1;31mGame of Life in 3D\x1b[0m");
    utilities::pause("Press \x1b[1;31mEnter to start\x1b[0m the simulation: ");
}

fn main() {
    setup();
    let rule = world::Rule {
        birth: [5, 5],
        survival: [4, 5],
    };
    let mut myWorld = world::World::new(
        rule,
        [(-10, -10, -10), (10, 10, 10)],
        "white".to_string(),
        "black".to_string(),
        "gray".to_string(),
    );
    for cell in [
        (0, 0, 1),
        (0, 0, 2),
        (1, 0, 0),
        (1, 1, 1),
        (1, 1, 2),
        (2, 0, 0),
        (2, 1, 1),
        (2, 1, 2),
        (3, 0, 1),
        (3, 0, 2),
    ] {
        myWorld.flipCell(cell).unwrap();
    }

    std::thread::sleep(std::time::Duration::from_secs(3));
}
