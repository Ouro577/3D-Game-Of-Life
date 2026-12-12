use iocraft::prelude::*;
use std::sync::{Arc, Mutex};

enum Answer {
    Number(i32),
    Choice(&'static str),
}

pub struct Question {
    header: String,
    prompt: String,
    default: Answer,
    options: Option<Vec<&'static str>>,
    placeholder: String,
    exclude: Option<usize>,
}

pub fn borderColor(alive: &str, background: &str) -> (u8, u8, u8) {
    match (
        alive.to_lowercase().as_str(),
        background.to_lowercase().as_str(),
    ) {
        ("white", "black") | ("black", "white") => (99, 99, 99),
        ("white", "blue") => (116, 163, 255),
        _ => (128, 128, 128),
    }
}

pub fn buildQuestions() -> Vec<Question> {
    let questions = vec![
        Question {
            header: "Dimensions".to_string(),
            prompt:
                "Enter the width of the world (The width of the world is -x to 0 to +x, enter x)"
                    .to_string(),
            default: Answer::Number(10),
            options: None,
            placeholder: " 10".to_string(),
            exclude: None,
        },
        Question {
            header: "Dimensions".to_string(),
            prompt:
                "Enter the height of the world (The height of the world is -y to 0 to +y, enter y)"
                    .to_string(),
            default: Answer::Number(10),
            options: None,
            placeholder: " 10".to_string(),
            exclude: None,
        },
        Question {
            header: "Dimensions".to_string(),
            prompt:
                "Enter the depth of the world (The depth of the world is -z to 0 to +z, enter z)"
                    .to_string(),
            default: Answer::Number(10),
            options: None,
            placeholder: " 10".to_string(),
            exclude: None,
        },
        Question {
            header: "Appearance".to_string(),
            prompt: "Choose the color of Alive Cells: ".to_string(),
            default: Answer::Choice("White"),
            options: Some(vec![
                "White",
                "Red",
                "Black",
                "Blue",
                "Green",
                "Pink",
                "Light Blue",
                "Lavender",
            ]),
            placeholder: " Eg: White".to_string(),
            exclude: None,
        },
        Question {
            header: "Appearance".to_string(),
            prompt: "Choose the color of the Background: ".to_string(),
            default: Answer::Choice("Black"),
            options: Some(vec![
                "White",
                "Red",
                "Black",
                "Blue",
                "Green",
                "Pink",
                "Light Blue",
                "Lavender",
            ]),
            placeholder: " Eg: Black".to_string(),
            exclude: Some(3), // Index counts from 0, so its 3 and not 4
        },
        Question {
            header: "Rules".to_string(),
            prompt: "Choose the rule set. Different rules give different behavior".to_string(),
            default: Answer::Choice("4555"),
            options: Some(vec!["4555", "5766", "5655", "6855"]),
            placeholder: " Eg: 4555".to_string(),
            exclude: None,
        },
    ];
    return questions;
}

pub fn visibleOptions(
    options: &Vec<&'static str>,
    exclude: Option<usize>,
    answers: &Vec<String>,
) -> Vec<&'static str> {
    options
        .iter()
        .filter(|option| match exclude {
            Some(j) => answers.get(j).map_or(true, |answer| answer != *option),
            None => true,
        })
        .cloned()
        .collect()
}

pub fn askQuestions(questions: Vec<Question>) -> Vec<String> {
    let answers = Arc::new(Mutex::new(Vec::new()));
    smol::block_on(
        element!(questionsScreen(questions: questions, answers: answers.clone())).fullscreen(),
    )
    .unwrap();
    let result = answers.lock().unwrap().clone();
    result
}

#[derive(Default, Props)]
struct ScreenProps {
    questions: Vec<Question>,
    answers: Arc<Mutex<Vec<String>>>,
}

#[component]
fn questionsScreen(mut hooks: Hooks, props: &ScreenProps) -> impl Into<AnyElement<'static>> {
    // React-like syntax below:

    let (width, height) = hooks.use_terminal_size();
    let mut value = hooks.use_state(|| String::new());
    let mut current = hooks.use_state(|| 0usize);
    let mut done = hooks.use_state(|| false);
    let system = hooks.use_context_mut::<SystemContext>();
    let mut selected = hooks.use_state(|| 0usize);
    let mut error = hooks.use_state(|| String::new());

    let total = props.questions.len();
    let optionCounts: Vec<usize> = props
        .questions
        .iter()
        .map(|q| q.options.as_ref().map_or(0, |o| o.len()))
        .collect();
    let defaultIndexes: Vec<usize> = props
        .questions
        .iter()
        .map(|q| match (&q.default, &q.options) {
            (Answer::Choice(d), Some(list)) => list.iter().position(|o| o == d).unwrap_or(0),
            _ => 0,
        })
        .collect();
    let default: Vec<String> = props
        .questions
        .iter()
        .map(|q| match &q.default {
            Answer::Number(number) => number.to_string(),
            Answer::Choice(choice) => choice.to_string(),
        })
        .collect();
    let optionLists: Vec<Option<Vec<&'static str>>> =
        props.questions.iter().map(|q| q.options.clone()).collect();
    let isNumber: Vec<bool> = props
        .questions
        .iter()
        .map(|q| matches!(q.default, Answer::Number(_)))
        .collect();
    let excludes: Vec<Option<usize>> = props.questions.iter().map(|q| q.exclude).collect();
    let defaults: Vec<Option<&'static str>> = props
        .questions
        .iter()
        .map(|q| match q.default {
            Answer::Choice(c) => Some(c),
            _ => None,
        })
        .collect();
    let shownAnswers: Vec<String> = props.answers.lock().unwrap().clone();
    let answers = props.answers.clone();

    hooks.use_terminal_events(move |event| match event {
        TerminalEvent::Key(KeyEvent { code, kind, .. }) if kind != KeyEventKind::Release => {
            let i = current.get();
            let visible = optionLists[i]
                .as_ref()
                .map(|list| visibleOptions(list, excludes[i], &answers.lock().unwrap()));
            let count = visible.as_ref().map_or(0, |v| v.len());

            match code {
                KeyCode::Up if count > 0 && selected.get() > 0 => selected -= 1,
                KeyCode::Down if count > 0 && selected.get() + 1 < count => selected += 1,
                KeyCode::Enter => {
                    let answer = if let Some(list) = &visible {
                        list[selected.get()].to_string()
                    } else if value.to_string().is_empty() {
                        default[i].clone()
                    } else {
                        value.to_string()
                    };
                    if isNumber[i] && !answer.parse::<i32>().is_ok_and(|n| n > 0) {
                        error.set("Please enter a valid positive number".to_string());
                        value.set(String::new());
                        return;
                    }

                    error.set(String::new());
                    answers.lock().unwrap().push(answer);
                    if current.get() + 1 >= total {
                        done.set(true);
                    } else {
                        current += 1;
                        value.set(String::new());
                        let next = current.get();
                        let index = match (&defaults[next], &optionLists[next]) {
                            (Some(d), Some(list)) => {
                                visibleOptions(list, excludes[next], &answers.lock().unwrap())
                                    .iter()
                                    .position(|o| o == d)
                                    .unwrap_or(0)
                            }
                            _ => 0,
                        };
                        selected.set(index);
                    }
                }
                _ => {}
            }
        }
        _ => {}
    });

    let question = &props.questions[current.get()];
    if done.get() {
        system.exit();
    }

    element! {
        View(
            width: width,
            height: height,
            background_color: Color::Black,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            padding: 3,
        ) {
            Text(
                content: format!("{} | {} of {}", question.header, current.get() + 1, total),
                color: Color::White,
                weight: Weight::Bold,
            )
            View(
                border_style: BorderStyle::Round,
                border_color: Color::White,
                flex_direction: FlexDirection::Column,
                padding: 2,
                width: 40
            ) {
                Text(
                    content: format!("{}", question.prompt),
                )
                #(if question.options.is_none() {
                    Some(element! {
                        Text(
                            content: "clicking enter without pressing any key will use the default value".to_string(),
                            color: Color::DarkGrey,
                        )
                    })
                } else { None })
                #(if !error.to_string().is_empty() {
                    Some(element! {
                        Text(
                            content: error.to_string(),
                            color: Color::Red
                        )
                    })
                } else { None })
                #(if question.options.is_none() {
                    Some(element! {
                        View(
                            height: 3,
                            border_style: BorderStyle::Round,
                            border_color: Color::White,
                            margin: 1,
                            flex_direction: FlexDirection::Column,
                        ) {
                            TextInput(
                                has_focus: true,
                                value: value.to_string(),
                                on_change: move |v| value.set(v),
                            )
                            #(if value.to_string().is_empty() {
                                Some(element! {
                                    View(position: Position::Absolute) {
                                        Text(content: question.placeholder.clone(), color: Color::DarkGrey)
                                    }
                                })
                            } else { None })
                        }
                    })
                } else { None })
                #(if let Some(all) = &question.options {
                    let list = visibleOptions(all, question.exclude, &shownAnswers);
                    Some(element! {
                        View(flex_direction: FlexDirection::Column) {
                            #(list.iter().enumerate().map(|(i, option)| {
                                let isDefault = i == selected.get();
                                let marker = if isDefault { ">" } else { "-" };
                                let color = if isDefault { Color::Red } else { Color::White };

                                element! {
                                    Text(content: format!("{} {}", marker, option), color: color)
                                }
                            }))
                        }
                    })
                } else { None })
            }
        }

    }
}
