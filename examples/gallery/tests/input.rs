//! The inputs of `shadcn_iced::input`.
mod common;

use common::Ui;
use iced::keyboard::key::Named;
use iced::widget::{column, container};
use iced_test::simulator::{Simulator, typewrite};
use shadcn_iced::button::button;
use shadcn_iced::input::input;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Input(String),
    Submit,
}

/// Clicks the input with the placeholder "Name", presses Enter, and tells
/// whether it submitted.
fn submits(input: shadcn_iced::input::Input<'static, Message>) -> bool {
    let mut ui = Simulator::with_size(
        iced::Settings::default(),
        (400.0, 200.0),
        container(input.into_text_input()).padding(20),
    );

    let _ = ui.click("Name").expect("the input");
    let _ = ui.tap_key(Named::Enter);

    ui.into_messages().any(|message| message == Message::Submit)
}

#[test]
fn an_enabled_input_submits() {
    assert!(submits(
        input("Name", "")
            .on_input(Message::Input)
            .on_submit(Message::Submit)
    ));
    // Whatever the order of the settings.
    assert!(submits(
        input("Name", "")
            .on_submit(Message::Submit)
            .on_input(Message::Input)
    ));
}

#[test]
fn a_disabled_input_does_not_submit() {
    assert!(!submits(input("Name", "").on_submit(Message::Submit)));
    assert!(!submits(
        input("Name", "")
            .on_input_maybe(None::<fn(String) -> Message>)
            .on_submit(Message::Submit)
    ));
}

/// A button, then an input whose value is "hello".
fn button_and_input() -> Ui<String, Message> {
    Ui::new("hello".to_owned(), |value| {
        column![
            button("Before").on_press(Message::Submit),
            input("Name", value).on_input(Message::Input),
        ]
        .into()
    })
    .on_message(|state, message| {
        if let Message::Input(value) = message {
            state.clone_from(value);
        }
    })
}

/// Like the `<input>` of browsers: typing replaces the text.
#[test]
fn tab_selects_the_text_of_the_input_it_focuses() {
    let mut ui = button_and_input();

    ui.tab();
    ui.tab();
    ui.send(typewrite("x"));
    assert_eq!(ui.state, "x");

    // The next keys do not select it again.
    ui.tap(Named::End);
    ui.send(typewrite("y"));
    assert_eq!(ui.state, "xy");

    // Left, then focused again.
    ui.shift_tab();
    ui.tab();
    ui.send(typewrite("z"));
    assert_eq!(ui.state, "z");
}

#[test]
fn shift_tab_selects_the_text_of_the_input_it_focuses() {
    let mut ui = button_and_input();

    // From the end of the page.
    ui.shift_tab();
    ui.send(typewrite("x"));
    assert_eq!(ui.state, "x");
}
