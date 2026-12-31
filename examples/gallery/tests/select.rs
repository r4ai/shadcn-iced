//! The highlight of the list of `shadcn_iced::select`: when it opens again,
//! and on a disabled option.
mod common;

use common::Ui;
use iced::Point;
use iced::keyboard::key::Named;
use iced::widget::container;
use shadcn_iced::select::select;

/// Away from the select and its list.
const AWAY: Point = Point::new(790.0, 590.0);

/// A select of "Apple", whose list was opened with a click.
fn opened() -> Ui<&'static str, &'static str> {
    let mut ui = Ui::new("Apple", |selected| {
        container(
            select(Some(*selected), |value| value)
                .option("Apple", "Apple")
                .option("Banana", "Banana")
                .option("Cherry", "Cherry")
                .disabled_option("Durian", "Durian"),
        )
        .padding(40)
        .into()
    })
    .on_message(|selected, value| *selected = value);

    ui.click("Apple");
    ui
}

#[test]
fn a_list_opened_again_highlights_the_selection() {
    // The second one is selected by the application in the meantime.
    for selected in ["Apple", "Cherry"] {
        let mut ui = opened();

        // Another option is hovered, and the list dismissed.
        let banana = ui.center("Banana").expect("an open list");
        ui.move_to(banana);
        ui.tap(Named::Escape);
        assert!(ui.messages.is_empty());

        // Opened again with the keyboard, away from the pointer.
        ui.state = selected;
        ui.move_to(AWAY);
        ui.tap(Named::Enter);
        ui.tap(Named::Enter);
        assert_eq!(ui.messages, [selected]);
    }
}

#[test]
fn the_keys_highlight_a_disabled_option_without_selecting_it() {
    let mut ui = opened();
    ui.move_to(AWAY);

    // Like Base UI, `End` stops on the disabled option, where `Enter` does
    // nothing: the list stays open.
    ui.tap(Named::End);
    ui.tap(Named::Enter);
    assert!(ui.messages.is_empty());
    assert!(ui.center("Banana").is_some());

    ui.tap(Named::ArrowUp);
    ui.tap(Named::Enter);
    assert_eq!(ui.messages, ["Cherry"]);
}
