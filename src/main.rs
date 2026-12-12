#![allow(warnings)]
#![allow(non_snake_case)]

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use std::time::{Duration, Instant};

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
// world::colorRGB(name: &str) -> (u8, u8, u8)
// world::World::new(rules, dimensions: [Cell; 2], aliveColor: String, backgroundColor: String, borderColor: (u8, u8, u8)) -> World
//   .inBounds(&Cell) -> bool
//   .flipCell(Cell) -> Result<(), String>
//   .index(&Cell) -> usize
//   .step()
// Fields: offsets, width, height, depth, rules, dimensions,
//         aliveColor, backgroundColor, aliveCells, borderColor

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

    for cell in [
        (0, 0, 0),
        (1, 0, 0),
        (0, 1, 0),
        (1, 1, 0),
        (0, 0, 1),
        (1, 0, 1),
        (0, 1, 1),
        (1, 1, 1),
        (2, 0, 0),
        (0, 2, 0),
    ] {
        world.flipCell(cell).unwrap();
    }

    let mut renderer = screen::startScreen();
    crossterm::terminal::enable_raw_mode().unwrap();

    let mut layer = world.depth / 2;
    let mut lastStep = Instant::now();

    loop {
        screen::drawLayer(&mut renderer, &world, layer);
        renderer.present().unwrap();

        if event::poll(Duration::from_millis(50)).unwrap() {
            if let Event::Key(key) = event::read().unwrap() {
                if key.kind != KeyEventKind::Release {
                    match key.code {
                        KeyCode::Up if layer + 1 < world.depth => layer += 1,
                        KeyCode::Down if layer > 0 => layer -= 1,
                        KeyCode::Char('q') => break,
                        _ => {}
                    }
                }
            }
        }

        if lastStep.elapsed() >= Duration::from_millis(500) {
            world.step();
            lastStep = Instant::now();
        }
    }
    crossterm::terminal::disable_raw_mode().unwrap();
}
