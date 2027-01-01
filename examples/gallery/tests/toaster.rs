//! The toasts of `shadcn_iced::sonner` and `shadcn_iced::toast`: their
//! timers and their hotkey.
mod common;

use common::Ui;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::time::{Duration, Instant};
use iced::widget::{column, text};
use iced::{Event, Point, window};
use iced_test::simulator;
use shadcn_iced::button::button;
use shadcn_iced::input::input;
use shadcn_iced::primitive::layer;
use shadcn_iced::{sonner, toast};

/// Dismisses a toast.
#[derive(Debug, Clone, PartialEq)]
struct Dismiss(u64);

/// A frame, `seconds` after `start`.
fn frame(start: Instant, seconds: u64) -> Event {
    Event::Window(window::Event::RedrawRequested(
        start + Duration::from_secs(seconds),
    ))
}

#[test]
fn toasts_removed_while_pressed_leave_the_timers_of_the_next_ones_running() {
    let mut ui = Ui::new(vec![1], |ids| {
        let toasts: Vec<_> = ids
            .iter()
            .map(|id| sonner::Toast::new(*id, "Saved"))
            .collect();
        sonner::toaster(text("Outside"), &toasts, Dismiss).into()
    });
    let start = Instant::now();
    let mut click = simulator::click();

    ui.update(frame(start, 0));
    let toast = ui.center("Saved").expect("the toast");
    ui.move_to(toast);
    ui.send(click.next());

    // Cleared by the application while the button is held.
    ui.state.clear();
    ui.update(frame(start, 0));
    ui.send(click.next());
    ui.move_to(Point::new(10.0, 10.0));

    ui.state.push(2);
    for seconds in [0, 1, 6] {
        ui.update(frame(start, seconds));
    }
    assert!(ui.messages.contains(&Dismiss(2)), "{:?}", ui.messages);
}

#[test]
fn a_toast_past_the_limit_still_times_out() {
    let mut ui = Ui::new((), |()| {
        let toasts = [
            toast::Toast::new(1, "First"),
            toast::Toast::new(2, "Second"),
        ];
        toast::toaster(text("Outside"), &toasts, Dismiss)
            .limit(1)
            .into()
    });
    let start = Instant::now();

    for seconds in [0, 1, 10] {
        ui.update(frame(start, seconds));
    }
    assert!(ui.messages.contains(&Dismiss(1)), "{:?}", ui.messages);
}

/// The page includes its overlays: the text typed would still go there.
#[test]
fn the_hotkey_takes_the_focus_of_a_dialog_of_the_page() {
    let mut ui = Ui::new((), |()| {
        let page = layer(
            text("Page"),
            input("Name", "").on_input(|_| Dismiss(0)),
            true,
        );

        toast::toaster(page, &[toast::Toast::new(1, "Saved")], Dismiss).into()
    });

    ui.redraw();
    ui.click("Name");
    let input = ui.focused();
    ui.tap(Named::F6);
    assert_ne!(ui.focused(), input, "the toasts");
    ui.send(simulator::typewrite("a"));
    assert_eq!(ui.messages, []);
}

/// The hidden toasts take no room, or they would push the others out of the
/// window.
#[test]
fn the_newest_toast_stays_in_the_window_however_many_there_are() {
    fn ids() -> std::ops::RangeInclusive<u64> {
        1..=30
    }

    let mut ui = Ui::new((), |()| {
        let toasts: Vec<_> = ids().map(|id| toast::Toast::new(id, "Saved")).collect();
        toast::toaster(text("Outside"), &toasts, Dismiss).into()
    });
    ui.redraw();
    let bottom = ui.center("Saved").map(|center| center.y);
    assert!(bottom.is_some_and(|y| y < 600.0), "a toast: {bottom:?}");

    let mut ui = Ui::new((), |()| {
        let toasts: Vec<_> = ids().map(|id| sonner::Toast::new(id, "Saved")).collect();
        sonner::toaster(text("Outside"), &toasts, Dismiss).into()
    });
    ui.redraw();
    let bottom = ui.center("Saved").map(|center| center.y);
    assert!(bottom.is_some_and(|y| y < 600.0), "of sonner: {bottom:?}");
}

#[test]
fn the_page_gets_its_focus_back_from_the_toasts() {
    // Whether the toast is shown.
    let mut ui = Ui::new(true, |shown| {
        let page = column![
            button("Page").on_press("page"),
            input("Name", "").on_input(|_| "typed"),
        ];
        let toast = sonner::Toast::new(1, "Saved").action("Undo", "undo");
        let toasts = if *shown { vec![toast] } else { Vec::new() };

        sonner::toaster(page, &toasts, |_| "dismiss").into()
    })
    .on_message(|shown, message| *shown &= *message != "undo");
    let hotkey = || Key::Character("t".into());

    ui.redraw();
    ui.click("Name");
    let input = ui.focused();

    // From the list of the toasts.
    ui.press(hotkey(), Modifiers::ALT);
    assert_ne!(ui.focused(), input);
    ui.tap(Named::Escape);
    assert_eq!(ui.focused(), input);

    // Once the toast that has it is removed.
    ui.press(hotkey(), Modifiers::ALT);
    ui.tap(Named::Tab);
    ui.tap(Named::Tab);
    ui.tap(Named::Enter);
    assert!(!ui.state);
    assert_eq!(ui.focused(), input);
    ui.send(simulator::typewrite("a"));
    assert_eq!(ui.messages.last(), Some(&"typed"));

    // Not after a click elsewhere.
    ui.state = true;
    ui.redraw();
    ui.press(hotkey(), Modifiers::ALT);
    ui.click("Page");
    assert_ne!(ui.focused(), input);
}

#[test]
fn the_controls_of_a_toast_past_the_limit_are_out_of_the_focus_order() {
    let mut ui = Ui::new(1, |count| {
        let toasts: Vec<_> = (1..=*count)
            .map(|id| toast::Toast::new(id, "Saved"))
            .collect();
        toast::toaster(text("Outside"), &toasts, Dismiss)
            .limit(1)
            .into()
    });

    // The close button of the first toast loses the focus when the second
    // one hides it.
    ui.redraw();
    ui.shift_tab();
    ui.focused();
    ui.state = 2;
    ui.redraw();
    ui.tap(Named::Enter);
    assert_eq!(ui.messages, []);

    ui.shift_tab();
    ui.focused();
    ui.tap(Named::Enter);
    assert_eq!(ui.messages, [Dismiss(2)]);
}

/// The page gives the focus up, so that one control shows it.
#[test]
fn the_hotkey_takes_the_focus_from_the_page() {
    let mut ui = Ui::new((), |()| {
        let toasts = [sonner::Toast::new(1, "Saved").action("Undo", "undo")];
        sonner::toaster(button("Page").on_press("page"), &toasts, |_| "dismiss").into()
    });

    ui.tab();
    let page = ui.focused();

    // Like sonner, the hotkey focuses the list of the toasts, then Tab the
    // toast itself, then its button.
    ui.press(Key::Character("t".into()), Modifiers::ALT);
    assert_ne!(ui.focused(), page, "the focus moved to the toasts");

    ui.tap(Named::Tab);
    let toast = ui.focused();
    // Enter on the toast itself does nothing.
    ui.tap(Named::Enter);
    assert!(ui.messages.is_empty());

    ui.tap(Named::Tab);
    let button = ui.focused();
    assert!(toast.contains(button.center()), "{button:?} in {toast:?}");
    ui.tap(Named::Enter);
    assert_eq!(ui.messages.first(), Some(&"undo"));
}
