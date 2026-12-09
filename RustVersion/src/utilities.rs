use std::process::Command;
use std::thread;
use std::time::Duration;

pub fn clear() {
    if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", "cls"]).status();
    } else {
        Command::new("clear").status();
    };
}

pub fn textLoading(needed_repeatings: u32, text: &str, spinnerType: u32) {
    let availableSpinnerTypes: [&[&str]; 3] = [
        &[".", "..", "..."],
        &[" |", " /", " —", " \\"],
        &[" ⠟", " ⠯", " ⠷", " ⠾", " ⠽", " ⠻"],
    ];

    let selectedSpinnerType = availableSpinnerTypes[spinnerType as usize - 1];

    let mut repeated: usize = 0;
    while repeated < needed_repeatings as usize * selectedSpinnerType.len() {
        thread::sleep(Duration::from_millis(75));
        clear();
        println!(
            "{}{}",
            text,
            selectedSpinnerType[repeated % selectedSpinnerType.len()]
        );
        repeated += 1;
    }
}
