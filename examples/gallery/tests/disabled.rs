//! Controls disabled while they have the focus: they lose it, and do not
//! have it back once enabled again.
mod common;

use common::Ui;
use iced::keyboard::key::Named;
use iced::widget::button;
use iced::{Element, Event};
use iced_test::simulator::{tap_key, typewrite};
use shadcn_iced::input::input;
use shadcn_iced::input_otp::input_otp;
use shadcn_iced::native_select::native_select;
use shadcn_iced::primitive::pressable;
use shadcn_iced::slider::slider;
use std::cell::Cell;
use std::fmt::Debug;

/// Checks that the control of `view`, given whether it is disabled, makes
/// `messages` of `keys` while it is focused, until it is disabled.
#[track_caller]
fn assert_loses_the_focus<Message: Debug + PartialEq + 'static>(
    view: fn(&bool) -> Element<'_, Message>,
    keys: impl IntoIterator<Item = Event>,
    messages: &[Message],
) {
    let keys: Vec<_> = keys.into_iter().collect();

    for press_while_disabled in [false, true] {
        let mut ui = Ui::new(false, view);
        ui.tab();
        ui.send(keys.clone());
        assert_eq!(ui.messages, messages, "focused");

        ui.state = true;
        ui.redraw();
        if press_while_disabled {
            ui.send(keys.clone());
        }
        ui.state = false;
        ui.redraw();
        ui.send(keys.clone());
        assert_eq!(ui.messages, messages, "disabled, then enabled again");
    }

    let mut ui = Ui::new(true, view);
    ui.redraw();
    ui.tab();
    ui.state = false;
    ui.redraw();
    ui.send(keys);
    assert_eq!(ui.messages, [], "out of the Tab order while disabled");
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Text(String),
    Submit,
}

#[test]
fn an_input_disabled_while_focused_loses_the_focus() {
    assert_loses_the_focus(
        |disabled| {
            input("Email", "")
                .on_input_maybe((!disabled).then_some(Message::Text))
                .on_submit(Message::Submit)
                .into()
        },
        typewrite("a").chain(tap_key(Named::Enter, None)),
        &[Message::Text("a".to_owned()), Message::Submit],
    );
}

#[test]
fn a_one_time_password_disabled_while_focused_loses_the_focus() {
    assert_loses_the_focus(
        |disabled| {
            input_otp(6, "123456", Message::Text)
                .on_submit(Message::Submit)
                .disabled(*disabled)
                .into()
        },
        tap_key(Named::Enter, None),
        &[Message::Submit],
    );
}

#[test]
fn a_native_select_disabled_while_focused_loses_the_focus() {
    assert_loses_the_focus(
        |disabled| {
            native_select(&["Apple", "Banana", "Cherry"][..], Some("Apple"), |fruit| {
                fruit
            })
            .disabled(*disabled)
            .into()
        },
        tap_key(Named::ArrowDown, None),
        &["Banana"],
    );
}

#[test]
fn a_slider_disabled_while_focused_loses_the_focus() {
    assert_loses_the_focus(
        |disabled| {
            slider(0.0..=100.0, 50.0, |value| value)
                .disabled(*disabled)
                .into()
        },
        tap_key(Named::ArrowRight, None),
        &[51.0],
    );
}

#[test]
fn a_pressable_disabled_while_focused_loses_the_focus() {
    assert_loses_the_focus(
        |disabled| {
            pressable("Press")
                .on_press(())
                .focusable(true)
                .disabled(*disabled)
                .into()
        },
        tap_key(Named::Enter, None),
        &[()],
    );
}

#[test]
fn a_pressable_disabled_while_focused_hides_its_ring() {
    let mut ui = Ui::new((false, Cell::new(false)), |(disabled, ring)| {
        pressable("Press")
            .on_press(())
            .focusable(true)
            .disabled(*disabled)
            .focus_style(|_, _, focused| {
                ring.set(focused);
                button::Style::default()
            })
            .into()
    });

    ui.tab();
    ui.tap(Named::Shift);
    ui.draw();
    assert!(ui.state.1.get(), "the ring of the focus");

    ui.state.0 = true;
    ui.draw();
    assert!(!ui.state.1.get(), "no ring once disabled");
}
