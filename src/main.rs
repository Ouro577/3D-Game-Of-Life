#![allow(warnings)]
#![allow(non_snake_case)]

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
// world::borderColor(alive: &str, background: &str) -> (u8, u8, u8)
// world::World::new(rules, dimensions: [Cell; 2], aliveColor: String, backgroundColor: String, borderColor: (u8, u8, u8)) -> World
//   .inBounds(&Cell) -> bool
//   .flipCell(Cell) -> Result<(), String>
//   .index(&Cell) -> usize
//   .step()
// Fields: offsets, width, height, depth, rules, dimensions,
//         aliveColor, backgroundColor, aliveCells, renderedCells, borderColor

mod setup;
// setup::greetUser()
// setup::setup() -> World

mod screen;
// screen::waitForSpecificKey(specificKeyChar: char, action: impl FnOnce())
// screen::startScreen() -> Renderer
// screen::clearScreen(renderer: &mut Renderer)

mod questions;
// questions::Answer { Number(i32), Choice(&'static str) }
// questions::Question { header, prompt, default, options, placeholder, exclude }
// questions::buildQuestions() -> Vec<Question>
// questions::askQuestions(questions: Vec<Question>) -> Vec<String>

fn main() {
    let mut world = setup::setup();
}
