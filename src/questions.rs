use iocraft::prelude::*;
use std::sync::{Arc, Mutex};

enum Answer {
    Choice(&'static str),
}

pub struct Question {
    header: String,
    prompt: String,
    slider: bool,
    default: Answer,
    options: Option<Vec<&'static str>>,
    exclude: Option<usize>,
}

pub fn buildQuestions() -> Vec<Question> {
    let questions = vec![
        Question {
            header: "Dimensions".to_string(),
            prompt:
                "Enter the width of the world (The width of the world is -x to 0 to +x, enter x)"
                    .to_string(),
            slider: true,
            default: Answer::Choice("10"),
            options: Some(vec!["10", "20", "40", "80", "150", "200"]),
            exclude: None,
        },
        Question {
            header: "Dimensions".to_string(),
            prompt:
                "Enter the height of the world (The height of the world is -y to 0 to +y, enter y)"
                    .to_string(),
            slider: true,
            default: Answer::Choice("10"),
            options: Some(vec!["10", "20", "40", "80", "150", "200"]),
            exclude: None,
        },
        Question {
            header: "Dimensions".to_string(),
            prompt:
                "Enter the depth of the world (The depth of the world is -z to 0 to +z, enter z)"
                    .to_string(),
            slider: true,
            default: Answer::Choice("10"),
            options: Some(vec!["10", "20", "40", "80", "150", "200"]),
            exclude: None,
        },
        Question {
            header: "Appearance".to_string(),
            prompt: "Choose the color of Alive Cells: ".to_string(),
            slider: false,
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
            exclude: None,
        },
        Question {
            header: "Appearance".to_string(),
            prompt: "Choose the color of the Background: ".to_string(),
            slider: false,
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
            exclude: Some(3), // Index counts from 0, so its 3 and not 4
        },
        Question {
            header: "Rules".to_string(),
            prompt: "Choose the rule set. Different rules give different behavior".to_string(),
            slider: false,
            default: Answer::Choice("4555"),
            options: Some(vec!["4555", "5766", "5655", "6855"]),
            exclude: None,
        },
        Question {
            header: "Starting Cells".to_string(),
            prompt:
                "Choose the starting cells. Different starting cells give WAY different outcomes"
                    .to_string(),
            slider: false,
            default: Answer::Choice("Glider"),
            options: Some(vec![
                "Glider",
                "Oscillator",
                "Center Blob",
                "Random",
                "Cube",
            ]),
            exclude: None,
        },
        Question {
            header: "Cells outlines".to_string(),
            prompt: "Choose if you want dark outlines around every cell".to_string(),
            slider: false,
            default: Answer::Choice("On"),
            options: Some(vec!["On", "Off"]),
            exclude: None,
        },
    ];
    return questions;
}

fn visibleOptions(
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
    let defaultTexts: Vec<String> = props
        .questions
        .iter()
        .map(|q| match &q.default {
            Answer::Choice(choice) => choice.to_string(),
        })
        .collect();
    let optionLists: Vec<Option<Vec<&'static str>>> =
        props.questions.iter().map(|q| q.options.clone()).collect();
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
                KeyCode::Left if count > 0 && selected.get() > 0 => selected -= 1,
                KeyCode::Right if count > 0 && selected.get() + 1 < count => selected += 1,
                KeyCode::Enter => {
                    let answer = if let Some(list) = &visible {
                        list[selected.get()].to_string()
                    } else if value.to_string().is_empty() {
                        defaultTexts[i].clone()
                    } else {
                        value.to_string()
                    };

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
                    content: question.prompt.clone(),
                )
                #(if !error.to_string().is_empty() {
                    Some(element! {
                        Text(
                            content: error.to_string(),
                            color: Color::Red
                        )
                    })
                } else { None })
                #(if question.slider {
                    let list = question.options.clone().unwrap_or_default();
                    let gap = 4;
                    let dots: Vec<String> = list.iter().enumerate().map(|(i, _)| if i == selected.get() { "●".to_string() } else { "○".to_string() }).collect();
                    let line = format!(" {}", dots.join(&"─".to_string().repeat(gap)));
                    let mut labels = String::new();
                    for (i, option) in list.iter().enumerate() {
                        let dotColumn = 1 + i * (gap + 1);
                        let start = dotColumn.saturating_sub(option.len() / 2);
                        while labels.chars().count() < start { labels.push(' '); }
                        labels.push_str(option);
                    }
                    Some(element! {
                        View(flex_direction: FlexDirection::Column, margin_top: 1, align_items: AlignItems::Center) {
                            View(flex_direction: FlexDirection::Column) {
                                Text(content: line, color: Color::Red)
                                Text(content: labels, color: Color::White)
                            }
                            Text(content: "<-/-> to change".to_string(), color: Color::DarkGrey)
                        }
                    })
                } else { None })
                #(if let (false, Some(all)) = (question.slider, &question.options) {
                    let list = visibleOptions(all, question.exclude, &shownAnswers);
                    Some(element! {
                        View(flex_direction: FlexDirection::Column) {
                            #(list.iter().enumerate().map(|(i, option)| {
                                let isSelected = i == selected.get();
                                let marker = if isSelected { ">" } else { "-" };
                                let color = if isSelected { Color::Red } else { Color::White };

                                element! {
                                    Text(content: format!("{} {}", marker, option), color: color)
                                }
                            }))
                        }
                    })
                } else { None })
            }
        Text(
            content: "Enter to confirm".to_string(),
            color: Color::DarkGrey,
        )
        }

    }
}
