use iocraft::prelude::*;

enum AnswerType {
    Number,
    Color,
    Choice,
}

struct Question {
    header: String,
    prompt: String,
    default: String,
    answerType: AnswerType,
}

#[component]
fn Screen(mut hooks: Hooks) -> impl Into<AnyElement<'static>> {
    let (width, height) = hooks.use_terminal_size();
    element! {
        View(
            width: width,
            height: height,
            background_color: Color::Black,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
        ) {
            Text(
                content: "Header name | x/n",

            )
            View(
                border_style: BorderStyle::Round,
                border_color: Color::White,
                flex_direction: FlexDirection::Column,
                padding: 1,
                width: 40
            ) {
                Text(
                    content: "Question Prompt"
                )
            }
        }

    }
}

pub fn askQuestions() {
    smol::block_on(element!(Screen).fullscreen()).unwrap();
}
