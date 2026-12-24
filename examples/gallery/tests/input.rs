//! The inputs of `shadcn_iced::input`.
use iced::keyboard::key::Named;
use iced::widget::container;
use iced_test::simulator::Simulator;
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
