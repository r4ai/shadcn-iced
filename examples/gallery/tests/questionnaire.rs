//! The keys of a `shadcn_iced::questionnaire` (`onKeyDown` of
//! `Questionnaire.Root`): the arrows move between radios and select them,
//! the letters pick a choice and Enter on a picked answer goes on.
mod common;

use common::Ui;
use iced::keyboard::{Key, Modifiers, key::Named};
use shadcn_iced::questionnaire::{Event, Question, State, questionnaire};
use std::sync::LazyLock;

static QUESTIONS: LazyLock<[Question; 3]> = LazyLock::new(|| {
    [
        Question::new("One")
            .choice("A")
            .choice("B")
            .choice("C")
            .input("Other")
            .required(true),
        Question::new("Two").choice("D").choice("E").multiple(true),
        Question::new("Three").choice("F").required(true),
    ]
});

/// The questions, once Tab focused the first choice.
fn focused() -> Ui<State, Event> {
    let mut ui = Ui::new(State::new(), |state| {
        questionnaire(&*QUESTIONS, state, |event| event)
            .shortcuts(true)
            .into()
    })
    .on_message(|state, event| {
        state.update(&*QUESTIONS, event.clone());
    });

    ui.tab();
    ui
}

fn letter(letter: &str) -> Key {
    Key::Character(letter.into())
}

/// Like native radios, whose group is a single stop.
#[test]
fn tab_reaches_the_picked_radio_from_both_sides() {
    let mut ui = focused();

    ui.tap(letter("b"));
    let picked = ui.focused();
    ui.tab();
    assert_ne!(ui.focused(), picked, "the freeform answer");
    ui.shift_tab();
    assert_eq!(ui.focused(), picked);
    ui.shift_tab();
    ui.tab();
    assert_eq!(ui.focused(), picked);
}

#[test]
fn arrows_select_radios_and_enter_goes_on_from_a_picked_choice() {
    let mut ui = focused();

    // Enter on a choice that is not picked does nothing.
    ui.tap(Named::Enter);
    assert_eq!(ui.state.current(), 0);
    assert!(ui.state.selected(0).is_empty());

    ui.tap(Named::ArrowDown);
    assert_eq!(ui.state.selected(0), [1]);
    ui.tap(Named::ArrowUp);
    assert_eq!(ui.state.selected(0), [0]);

    // A letter picks its choice.
    ui.tap(letter("c"));
    assert_eq!(ui.state.selected(0), [2]);
    ui.tap(letter("a"));
    assert_eq!(ui.state.selected(0), [0]);

    ui.tap(Named::Enter);
    assert_eq!(ui.state.current(), 1);
}

#[test]
fn letters_toggle_checkboxes_and_left_goes_back() {
    let mut ui = focused();

    ui.tap(letter("b"));
    ui.tap(Named::Enter);
    assert_eq!(ui.state.current(), 1);

    ui.tab();
    ui.tap(letter("b"));
    assert_eq!(ui.state.selected(1), [1]);
    ui.tap(letter("B"));
    assert!(ui.state.selected(1).is_empty(), "toggled off");

    // The arrows only move the focus between checkboxes.
    ui.tap(Named::ArrowDown);
    assert!(ui.state.selected(1).is_empty());

    // Unanswered: Right stays, Left goes back.
    ui.tap(Named::ArrowRight);
    assert_eq!(ui.state.current(), 1);
    ui.tap(Named::ArrowLeft);
    assert_eq!(ui.state.current(), 0);
}

#[test]
fn ctrl_enter_submits_the_question() {
    let mut ui = focused();

    ui.press(Named::Enter, Modifiers::CTRL);
    assert!(ui.state.is_invalid(), "required and unanswered");
    ui.tap(Named::Space);
    ui.press(Named::Enter, Modifiers::CTRL);
    assert_eq!(ui.state.current(), 1);
}

#[test]
fn the_arrows_go_around_through_the_freeform_answer() {
    let mut ui = focused();

    ui.tap(Named::ArrowDown);
    assert_eq!(ui.state.selected(0), [1]);

    // Up from the first radio reaches the input, after the last one.
    ui.tap(Named::ArrowUp);
    ui.tap(Named::ArrowUp);
    assert_eq!(ui.state.selected(0), [0], "the input selects nothing");

    // A letter typed in the input picks no choice.
    ui.tap(letter("b"));
    assert_eq!(ui.state.selected(0), [0]);

    // Up from the empty input: the last choice, which the radio selects.
    ui.tap(Named::ArrowUp);
    assert_eq!(ui.state.selected(0), [2]);

    // Down from the last choice: the input, then the first choice.
    ui.tap(Named::ArrowDown);
    assert_eq!(ui.state.selected(0), [2]);
    ui.tap(Named::ArrowDown);
    assert_eq!(ui.state.selected(0), [0]);
}
