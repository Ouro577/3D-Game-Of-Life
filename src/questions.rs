use iocraft::prelude::*;

enum Answer {
    Number(i32),
    Color(String),
    Choice(u16),
}

struct Question {
    header: String,
    prompt: String,
    default: Answer,
    options: Option<Vec<u16>>,
    placeholder: String,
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

pub fn askQuestions() {
    let questions = vec![
        Question {
            header: "Dimensions".to_string(),
            prompt:
                "Enter the width of the world (The width of the world is -x to 0 to +x, enter x)"
                    .to_string(),
            default: Answer::Number(10),
            options: None,
            placeholder: " 10".to_string(),
        },
        Question {
            header: "Dimensions".to_string(),
            prompt:
                "Enter the height of the world (The height of the world is -y to 0 to +y, enter y)"
                    .to_string(),
            default: Answer::Number(10),
            options: None,
            placeholder: " 10".to_string(),
        },
        Question {
            header: "Dimensions".to_string(),
            prompt:
                "Enter the depth of the world (The depth of the world is -z to 0 to +z, enter z)"
                    .to_string(),
            default: Answer::Number(10),
            options: None,
            placeholder: " 10".to_string(),
        },
        Question {
            header: "Appearance".to_string(),
            prompt: "Enter the color of Alive Cells ('White', 'Red', 'Black')".to_string(),
            default: Answer::Color("White".to_string()),
            options: None,
            placeholder: " Eg: White".to_string(),
        },
        Question {
            header: "Appearance".to_string(),
            prompt: "Enter the color of the Background ('Black', 'Blue', 'White')".to_string(),
            default: Answer::Color("Black".to_string()),
            options: None,
            placeholder: " Eg: Black".to_string(),
        },
        Question {
            header: "Rules".to_string(),
            prompt: "Choose the rule set. Different rules give different behavior".to_string(),
            default: Answer::Choice(4555),
            options: Some(vec![4555, 5766, 5655, 6855]),
            placeholder: " Eg: 4555".to_string(),
        },
    ];
    smol::block_on(
        element!(questionsScreen(
            header: questions[0].header.clone(),
            prompt: questions[0].prompt.clone(),
            placeholder: questions[0].placeholder.clone(),
            current: 1,
            total: questions.len() as i32,
        ))
        .fullscreen(),
    )
    .unwrap();
}

#[derive(Default, Props)]
struct ScreenProps {
    header: String,
    prompt: String,
    current: i32,
    total: i32,
    placeholder: String,
}

#[component]
fn questionsScreen(mut hooks: Hooks, props: &ScreenProps) -> impl Into<AnyElement<'static>> {
    let (width, height) = hooks.use_terminal_size();
    let mut value = hooks.use_state(|| String::new());
    let mut current = hooks.use_state(|| props.current);
    let mut done = hooks.use_state(|| false);
    let mut system = hooks.use_context_mut::<SystemContext>();

    let total = props.total;
    hooks.use_terminal_events(move |event| match event {
        TerminalEvent::Key(KeyEvent {
            code: KeyCode::Enter,
            kind,
            ..
        }) if kind != KeyEventKind::Release => {
            if current.get() >= total {
                done.set(true)
            } else {
                current += 1;
            }
        }
        _ => {}
    });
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
                content: format!("{} | {} of {}", props.header, current, props.total),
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
                    content: format!("{}", props.prompt),
                )
                View(
                    height: 3,
                    border_style: BorderStyle::Round,
                    border_color: Color::White,
                    margin: 1,
                ) {
                    TextInput(
                        has_focus: true,
                        value: value.to_string(),
                        on_change: move |v| value.set(v),
                    )

                    #(if value.to_string().is_empty() {
                        Some(element! {
                            View(position: Position::Absolute) {
                                Text(content: props.placeholder.clone(), color: Color::DarkGrey)
                            }
                        })
                    } else { None })
                }
            }
        }

    }
}
