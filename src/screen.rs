use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use opentui_rust::{Renderer, RendererOptions};

pub fn startScreen() -> Renderer {
    let (cols, rows) = crossterm::terminal::size().unwrap();

    let options = RendererOptions {
        enable_mouse: false,
        query_capabilities: false,
        ..Default::default()
    };

    Renderer::new_with_options(cols as u32, rows as u32, options).unwrap()
}

pub fn clearScreen(renderer: &mut Renderer) {
    renderer.clear();
    renderer.present().unwrap();
}

pub fn waitForSpecificKey(specificKeyChar: char, action: impl FnOnce()) {
    loop {
        if let Event::Key(key) = event::read().unwrap() {
            if key.code == KeyCode::Char(specificKeyChar) && key.kind != KeyEventKind::Release {
                action();
                break;
            }
        }
    }
}
