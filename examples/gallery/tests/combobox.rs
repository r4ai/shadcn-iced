//! Emptying the input of `shadcn_iced::combobox`, and `Escape` on it.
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

fn simulator(combobox: Combobox<'static, &'static str, Message>) -> Simulator<'static, Message> {
    shadcn_iced::animation::set_enabled(false);

    Simulator::with_size(
        iced::Settings::default(),
        (400.0, 300.0),
        container(combobox).padding(20),
    )
}

#[test]
fn escape_on_the_closed_list_clears_and_keeps_the_focus() {
    let mut ui = simulator(next().on_clear(Message::Clear));

    let _ = ui.click("Next.js").expect("the input");
    let _ = ui.tap_key(Named::Escape);
    // Still focused, the input opens the list.
    let _ = ui.tap_key(Named::ArrowDown);
    assert!(ui.find("Remix").is_ok());

    let messages: Vec<_> = ui.into_messages().collect();
    assert!(messages.contains(&Message::Clear));
}

#[test]
fn closing_the_list_drops_the_query() {
    let mut ui = simulator(
        combobox(Some("next"), Message::Select, "re", Message::Query)
            .option("next", "Next.js")
            .option("remix", "Remix"),
    );

    let _ = ui.click("re").expect("the input");
    let _ = ui.tap_key(Named::ArrowDown);
    assert!(ui.find("Remix").is_ok());
    // The open list takes `Escape`, and its closing drops the query: the
    // input shows the selection again.
    let _ = ui.tap_key(Named::Escape);

    let messages: Vec<_> = ui.into_messages().collect();
    assert_eq!(messages, [Message::Query(String::new())]);
}
