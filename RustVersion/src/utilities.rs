use std::process::Command;

pub fn clear() {
    if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", "cls"]).status();
    } else {
        Command::new("clear").status();
    };
}
