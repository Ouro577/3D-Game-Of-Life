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

mod ascii;
// ascii::renderCubes(renderer, world, rotation, size)

mod flat;
// flat::renderLayer(renderer, world, z)
// flat::renderWorld(renderer, world, rotation)

mod pixels;
// pixels::renderPixels(renderer, world, yaw, pitch, zoom)

fn main() {
    let mut world = setup::setup();

    let mut renderer = screen::startScreen();
    crossterm::terminal::enable_raw_mode().unwrap();

    let mut rotation = 0;
    let mut zoom: usize = 0;
    let mut lastStep = Instant::now();

    loop {
        if zoom == 0 {
            flat::renderWorld(&mut renderer, &world, rotation);
        } else {
            ascii::renderCubes(&mut renderer, &world, rotation, zoom);
        }
        renderer.present().unwrap();

        if event::poll(Duration::from_millis(50)).unwrap() {
            if let Event::Key(key) = event::read().unwrap() {
                if key.kind != KeyEventKind::Release {
                    match key.code {
                        KeyCode::Left => rotation -= 1,
                        KeyCode::Right => rotation += 1,
                        KeyCode::Char('+') | KeyCode::Char('=') if zoom < 4 => zoom += 1,
                        KeyCode::Char('-') if zoom > 0 => zoom -= 1,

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
