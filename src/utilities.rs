use std::io::{self, Write};
use std::num::ParseIntError;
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

pub fn getString(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    return input.trim().to_string();
}

pub fn getNumber(prompt: &str, default: i32) -> i32 {
    let input = getString(prompt);
    if input.is_empty() {
        return default;
    }
    return input.parse::<i32>().unwrap_or(default);
}

pub fn pause(prompt: &str) {
    getString(prompt);
}

pub fn parseCell(cellPositionsUnparsed: &str) -> Result<(i32, i32, i32), String> {
    let parts: Vec<&str> = cellPositionsUnparsed.split(',').map(|p| p.trim()).collect();
    if parts.len() != 3 {
        return Err(format!("Expected 3 parts, got {}", parts.len()));
    }
    let x = parts[0]
        .parse::<i32>()
        .map_err(|_| format!("'{}' is not a number", parts[0]))?;
    let y = parts[1]
        .parse::<i32>()
        .map_err(|_| format!("'{}' is not a number", parts[1]))?;
    let z = parts[2]
        .parse::<i32>()
        .map_err(|_| format!("'{}' is not a number", parts[2]))?;
    Ok((x, y, z))
}

pub fn yesNo(prompt: &str, default: &char) -> bool {
    loop {
        let input = getString(&format!(
            "{} {}: ",
            prompt,
            if default.to_ascii_lowercase() == 'y' {
                "[n/Y]"
            } else {
                "[N/y]"
            },
        ));
        match input.to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            "" => return default.to_ascii_lowercase() == 'y',
            _ => println!("Invalid input. Please enter 'y' or 'n'."),
        }
    }
}

pub fn askQuestion(question: &str, header: &str, defaultChoice: i32, max: i32) -> i32 {
    clear();
    let partsOfQuestion: Vec<&str> = question.split("\n").collect();
    let longestQuestionPart = partsOfQuestion
        .iter()
        .map(|part| part.chars().count())
        .max()
        .unwrap_or(0);

    let prefix = "|~~~ ";
    let suffix = " ~~~|";
    let used = prefix.chars().count() + header.chars().count() + suffix.chars().count();
    let fill = longestQuestionPart.saturating_sub(used).max(1);
    println!("{}{}{}{}", prefix, header, " ".repeat(fill), suffix);

    let choice = getNumber(question, defaultChoice);
    if choice < 1 || choice > max {
        return defaultChoice;
    }

    return choice;
}
