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

    let mut yaw: f32 = 0.6;
    let mut pitch: f32 = 0.45;
    let mut lastStep = Instant::now();

    let mut zoom: f32 = 1.0;
    let mut zoomTarget: f32 = 1.0;

    let mut yawTarget: f32 = yaw;
    let mut pitchTarget: f32 = pitch;

    loop {
        let (cols, rows) = crossterm::terminal::size().unwrap();

        if (cols as u32, rows as u32) != renderer.size() {
            renderer.resize(cols as u32, rows as u32).unwrap();
        }

        pixels::renderPixels(&mut renderer, &world, yaw, pitch, zoom);
        renderer.invalidate();
        renderer.present().unwrap();

        yaw += (yawTarget - yaw) * 0.25;
        pitch += (pitchTarget - pitch) * 0.25;

        if event::poll(Duration::from_millis(30)).unwrap() {
            if let Event::Key(key) = event::read().unwrap() {
                if key.kind != KeyEventKind::Release {
                    match key.code {
                        KeyCode::Left => yawTarget -= 0.3,
                        KeyCode::Right => yawTarget += 0.3,
                        KeyCode::Up => pitchTarget = (pitchTarget + 0.15).min(1.5),
                        KeyCode::Down => pitchTarget = (pitchTarget - 0.15).max(-1.5),
                        KeyCode::Char('+') | KeyCode::Char('=') => {
                            zoomTarget = (zoomTarget * 1.1).min(8.0)
                        }
                        KeyCode::Char('-') | KeyCode::Char('_') => {
                            zoomTarget = (zoomTarget / 1.1).max(0.25)
                        }
                        KeyCode::Char('q') => break,
                        _ => {}
                    }
                }
            }
        }

        zoom += (zoomTarget - zoom) * 0.25;

        if lastStep.elapsed() >= Duration::from_millis(500) {
            world.step();
            lastStep = Instant::now();
        }
    }
    crossterm::terminal::disable_raw_mode().unwrap();
}
