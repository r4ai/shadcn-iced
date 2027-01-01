//! A `shadcn_iced::input_otp` edited with the arrows, like input-otp.
mod common;

use common::Ui;
use iced::keyboard::key::Named;
use iced_test::simulator::typewrite;
use shadcn_iced::input_otp::input_otp;
use shadcn_iced::primitive::Otp;
use std::cell::Cell;
use std::time::Duration;

#[test]
fn the_arrows_select_a_slot_that_the_next_character_replaces() {
    let mut ui = Ui::new("12".to_owned(), |code| {
        input_otp(6, code, |code| code).into()
    })
    .on_message(String::clone_from);

    ui.tab();
    ui.tap(Named::ArrowLeft);
    ui.send(typewrite("9"));
    assert_eq!(ui.state, "19", "the second slot is replaced");

    // Back from the end, then back again from the selected slot.
    ui.tap(Named::ArrowLeft);
    ui.tap(Named::ArrowLeft);
    ui.send(typewrite("7"));
    assert_eq!(ui.state, "79", "the first slot is replaced");
}

/// Whether the caret is drawn after `keys`, pressed half a blink after the
/// focus.
fn caret_drawn(keys: &[Named]) -> bool {
    let mut ui = Ui::new(Cell::new(false), |caret| {
        Otp::new(6, "12", |code| code)
            .draw(|_, _, _, status| caret.set(status.caret))
            .into()
    });

    ui.tab();
    ui.redraw();
    std::thread::sleep(Duration::from_millis(750));
    for key in keys {
        ui.tap(*key);
    }
    ui.draw();

    ui.state.get()
}

#[test]
fn the_caret_blinks_anew_in_the_slot_it_moves_to() {
    // Off by now where it stays, but on again in another slot.
    assert!(!caret_drawn(&[]));
    assert!(caret_drawn(&[Named::ArrowLeft, Named::End]));
}
