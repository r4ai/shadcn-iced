//! The keys of `shadcn_iced::combobox`: emptying its input, `Escape`,
//! `Tab`, and the item its list opens on.
mod common;

use common::Ui;
use iced::Element;
use iced::advanced::widget::operation::focusable;
use iced::keyboard::key::Named;
use iced::widget::{column, container};
use iced_test::simulator::Simulator;
use shadcn_iced::combobox::{Combobox, combobox};
use shadcn_iced::input::input;
use shadcn_iced::primitive::layer;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Select(&'static str),
    Query(String),
    Clear,
    Dismiss,
}

fn frameworks(
    selected: Option<&'static str>,
    query: &'static str,
) -> Combobox<'static, &'static str, Message> {
    combobox(selected, Message::Select, query, Message::Query)
        .placeholder("Select a framework")
        .option("next", "Next.js")
        .option("remix", "Remix")
        .option("astro", "Astro")
}

/// Clicks the input, which shows `text`, then presses `keys`.
fn press(
    content: impl Into<Element<'static, Message>>,
    text: &str,
    keys: impl IntoIterator<Item = Named>,
) -> Simulator<'static, Message> {
    shadcn_iced::animation::set_enabled(false);

    let mut ui = Simulator::with_size(
        iced::Settings::default(),
        (400.0, 300.0),
        container(content).padding(20),
    );
    let _ = ui.click(text).expect("the input");

    for key in keys {
        let _ = ui.tap_key(key);
    }

    ui
}

fn messages(ui: Simulator<'_, Message>) -> Vec<Message> {
    ui.into_messages().collect()
}

/// The keys that delete the text of the selection.
fn empty() -> impl Iterator<Item = Named> {
    std::iter::once(Named::End).chain([Named::Backspace; "Next.js".len()])
}

#[test]
fn emptying_the_input_clears_the_selection() {
    let combobox = frameworks(Some("next"), "").on_clear(Message::Clear);
    let messages = messages(press(combobox, "Next.js", empty()));

    assert_eq!(messages.last(), Some(&Message::Clear));
    assert!(!messages.contains(&Message::Query(String::new())));
}

#[test]
fn without_on_clear_emptying_the_input_empties_the_query() {
    let messages = messages(press(frameworks(Some("next"), ""), "Next.js", empty()));

    assert_eq!(messages.last(), Some(&Message::Query(String::new())));
}

#[test]
fn escape_on_the_closed_list_clears_and_keeps_the_focus() {
    let combobox = frameworks(Some("next"), "").on_clear(Message::Clear);
    // Still focused, the input opens the list.
    let mut ui = press(combobox, "Next.js", [Named::Escape, Named::ArrowDown]);

    assert!(ui.find("Remix").is_ok());
    assert!(messages(ui).contains(&Message::Clear));
}

#[test]
fn escape_with_nothing_to_clear_dismisses_the_dialog_around() {
    for (selected, text) in [(None, "Select a framework"), (Some("next"), "Next.js")] {
        // Without `on_clear`, the selection cannot be cleared either.
        let mut combobox = frameworks(selected, "");
        if selected.is_none() {
            combobox = combobox.on_clear(Message::Clear);
        }
        let dialog = layer("Page", combobox, true).on_dismiss(Message::Dismiss);

        // Still focused, the input opens the list.
        let mut ui = press(dialog, text, [Named::Escape, Named::ArrowDown]);
        assert!(ui.find("Remix").is_ok());
        assert_eq!(messages(ui), [Message::Dismiss]);
    }
}

#[test]
fn escape_after_the_focus_moved_on_keeps_the_selection() {
    let mut ui = Ui::new((), |()| {
        column![
            frameworks(Some("next"), "").on_clear(Message::Clear),
            input("Name", "").id("name").on_input(Message::Query),
        ]
        .into()
    });

    ui.click("Next.js");
    // By the application, e.g. once an item is selected.
    ui.operate(Box::new(focusable::focus::<()>("name".into())));
    ui.tap(Named::Escape);
    assert_eq!(ui.messages, []);
}

/// An empty query clears the selection of some applications: after it, it
/// would lose the item just selected.
#[test]
fn the_query_is_dropped_before_an_item_is_selected() {
    let expected = [Message::Query(String::new()), Message::Select("remix")];
    let open = || press(frameworks(None, "re"), "re", [Named::ArrowDown]);

    let mut ui = open();
    let _ = ui.tap_key(Named::ArrowDown);
    let _ = ui.tap_key(Named::Enter);
    assert_eq!(messages(ui), expected);

    let mut ui = open();
    let _ = ui.click("Remix").expect("the item");
    assert_eq!(messages(ui), expected);
}

#[test]
fn closing_the_list_drops_the_query() {
    let mut ui = press(frameworks(Some("next"), "re"), "re", [Named::ArrowDown]);
    assert!(ui.find("Remix").is_ok());

    // The open list takes `Escape`, and its closing drops the query: the
    // input shows the selection again.
    let _ = ui.tap_key(Named::Escape);
    assert_eq!(messages(ui), [Message::Query(String::new())]);
}

#[test]
fn the_list_opens_on_the_selected_item_else_on_the_first_one() {
    for (selected, text, highlighted) in [
        (Some("remix"), "Remix", "remix"),
        (None, "Select a framework", "next"),
    ] {
        let ui = press(
            frameworks(selected, ""),
            text,
            [Named::ArrowDown, Named::Enter],
        );
        assert_eq!(messages(ui), [Message::Select(highlighted)]);
    }
}

#[test]
fn tab_closes_the_list() {
    let mut ui = press(frameworks(Some("remix"), ""), "Remix", [Named::ArrowDown]);
    assert!(ui.find("Astro").is_ok());

    let _ = ui.tap_key(Named::Tab);
    assert!(ui.find("Astro").is_err());
}
