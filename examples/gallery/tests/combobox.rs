//! Emptying the input of `shadcn_iced::combobox`.
use iced::keyboard::key::Named;
use iced::widget::container;
use iced_test::simulator::Simulator;
use shadcn_iced::combobox::{Combobox, combobox};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Select(&'static str),
    Query(String),
    Clear,
}

fn next() -> Combobox<'static, &'static str, Message> {
    combobox(Some("next"), Message::Select, "", Message::Query)
        .placeholder("Select a framework")
        .option("next", "Next.js")
        .option("remix", "Remix")
}

/// Clicks the input showing the selection, deletes its text, and returns
/// the messages.
fn empty(combobox: Combobox<'static, &'static str, Message>) -> Vec<Message> {
    shadcn_iced::animation::set_enabled(false);

    let mut ui = Simulator::with_size(
        iced::Settings::default(),
        (400.0, 300.0),
        container(combobox).padding(20),
    );

    let _ = ui.click("Next.js").expect("the input");
    let _ = ui.tap_key(Named::End);

    for _ in 0.."Next.js".len() {
        let _ = ui.tap_key(Named::Backspace);
    }

    ui.into_messages().collect()
}

#[test]
fn emptying_the_input_clears_the_selection() {
    let messages = empty(next().on_clear(Message::Clear));

    assert_eq!(messages.last(), Some(&Message::Clear));
    assert!(!messages.contains(&Message::Query(String::new())));
}

#[test]
fn without_on_clear_emptying_the_input_empties_the_query() {
    let messages = empty(next());

    assert_eq!(messages.last(), Some(&Message::Query(String::new())));
}
