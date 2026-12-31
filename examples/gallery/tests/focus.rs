//! The Tab order, and the focus of the controls of a changing view.
mod common;

use common::Ui;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::widget::{column, row, text};
use iced_test::selector::Candidate;
use shadcn_iced::bubble::bubble;
use shadcn_iced::button::button;
use shadcn_iced::code_block::code_block;
use shadcn_iced::icon::lucide;
use shadcn_iced::primitive::{Focus, Pressable, keys, roving};
use shadcn_iced::radio_group::radio_group;
use shadcn_iced::scroll_area::scroll_area;
use shadcn_iced::sidebar::{group, item, layout, sidebar};

/// An interactive bubble is a `<button>`.
#[test]
fn tab_reaches_an_interactive_bubble_and_enter_presses_it() {
    let mut ui = Ui::new((), |()| bubble("I forgot my password").on_press(()).into());

    ui.tab();
    ui.focused();
    ui.tap(Named::Enter);
    assert_eq!(ui.messages, [()]);
}

/// The content (`tabIndex={0}`) comes after the floating actions in the DOM.
#[test]
fn the_content_of_a_code_block_is_a_tab_stop_after_its_actions() {
    for floating in [true, false] {
        let mut ui = Ui::new(floating, |floating| {
            code_block("pnpm add ai")
                .copy_button((), false)
                .floating_actions(*floating)
                .into()
        });

        ui.tab();
        assert!(ui.focused().width < 40.0, "the copy button");
        ui.tab();
        assert!(ui.focused().width > 400.0, "the content");
        ui.shift_tab();
        assert!(ui.focused().width < 40.0, "the copy button again");

        // Enter presses the button, not the content.
        ui.tap(Named::Enter);
        assert_eq!(ui.messages, [()]);
    }
}

/// Like a `<button>` of the DOM, which stays in place.
#[test]
fn a_button_keeps_the_focus_when_the_sidebar_collapses_and_expands() {
    #[derive(Clone)]
    enum Message {
        Collapse(bool),
        Pick,
    }

    let mut ui = Ui::new(false, |collapsed| {
        let nav = sidebar()
            .group(
                group("Platform")
                    .item(
                        item("Playground")
                            .icon(lucide::SQUARE_TERMINAL)
                            .on_press(Message::Pick),
                    )
                    // With nested items, hidden while collapsed.
                    .item(
                        item("Models")
                            .icon(lucide::BOT)
                            .on_press(Message::Pick)
                            .child(item("Explorer").on_press(Message::Pick)),
                    ),
            )
            .collapsed(*collapsed)
            .on_toggle(Message::Collapse);

        layout(nav, text("Main"))
    })
    .on_message(|state, message| {
        if let Message::Collapse(collapsed) = message {
            *state = *collapsed;
        }
    });

    ui.tab();
    ui.tab();
    let models = ui.focused();

    ui.press(Key::Character("b".into()), Modifiers::CTRL);
    assert!(ui.state, "collapsed");
    assert!(ui.focused().width < models.width);

    ui.press(Key::Character("b".into()), Modifiers::CTRL);
    assert!(!ui.state, "expanded");
    assert_eq!(ui.focused(), models);
}

/// A key that the region handles, like the `onKeyDownCapture` of a
/// carousel, still makes the focus `:focus-visible`.
#[test]
fn a_key_handled_by_the_region_shows_the_focus_of_the_control_clicked() {
    let mut ui = Ui::new((), |()| {
        keys(button("Next").on_press("press"), |key, _| {
            (*key == Key::Named(Named::ArrowRight)).then_some("next")
        })
        .into()
    });
    // Whether the focused controls show it.
    let visible = |candidate: Candidate<'_>| match candidate {
        Candidate::Custom { state, .. } => state
            .downcast_ref::<Focus>()
            .filter(|focus| focus.is_focused())
            .map(Focus::is_visible),
        _ => None,
    };

    ui.click("Next");
    assert_eq!(ui.find_all(visible), [false], "focused with the pointer");
    ui.tap(Named::ArrowRight);
    assert_eq!(ui.find_all(visible), [true], "a key was pressed");
    assert_eq!(ui.messages, ["press", "next"]);
}

/// A scroll area of `lines` lines, then a radio group.
fn scroll_area_and_radios(lines: usize) -> Ui<usize, usize> {
    Ui::new(lines, |lines| {
        let lines = column((0..*lines).map(|line| text(format!("Line {line}")).into()));

        column![
            scroll_area(lines).height(120),
            radio_group(Some(0), |value| value)
                .option(0, "Default")
                .option(1, "Comfortable")
                .option(2, "Compact"),
        ]
        .into()
    })
}

#[test]
fn the_arrows_reach_a_group_tabbed_to_after_a_scroll_area_was_clicked() {
    let mut ui = scroll_area_and_radios(40);

    ui.click("Line 1");
    ui.tab();
    ui.tap(Named::ArrowDown);
    assert_eq!(ui.messages, [1]);
}

/// Like the viewports of Base UI, which have a `tabIndex` then.
#[test]
fn a_scroll_area_is_a_tab_stop_only_if_it_overflows() {
    let mut ui = scroll_area_and_radios(40);

    ui.tab();
    // The arrows scroll the area, which has the focus.
    ui.tap(Named::ArrowDown);
    assert_eq!(ui.messages, []);
    ui.tab();
    ui.tap(Named::ArrowDown);
    assert_eq!(ui.messages, [1]);

    let mut ui = scroll_area_and_radios(2);

    ui.tab();
    ui.tap(Named::ArrowDown);
    assert_eq!(ui.messages, [1]);
}

/// The control clicked has the focus, rather than the area around it.
#[test]
fn tab_moves_on_from_a_control_clicked_in_a_scroll_area() {
    let mut ui = Ui::new((), |()| {
        let labels = ["A", "B", "C"];
        let buttons = column(labels.map(|label| button(label).on_press(label).into()));

        scroll_area(buttons).height(40).into()
    });

    ui.click("A");
    // The arrows still scroll the area, which does not take the focus.
    ui.tap(Named::ArrowDown);
    ui.focused();
    ui.tab();
    ui.focused();
    ui.tap(Named::Enter);
    ui.shift_tab();
    ui.focused();
    ui.tap(Named::Enter);
    assert_eq!(ui.messages, ["A", "B", "A"]);
}

#[test]
fn a_scroll_area_that_fits_is_no_tab_stop_whatever_it_contains() {
    let mut ui: Ui<(), ()> = Ui::new((), |()| {
        let lines = column((0..40).map(|line| text(format!("Line {line}")).into()));

        scroll_area(column![text("Log"), scroll_area(lines).height(120)])
            .height(300)
            .into()
    });

    ui.tab();
    assert_eq!(ui.focused().height, 120.0, "the inner one");
}

/// The innermost area clicked has the focus, and not the one around it.
#[test]
fn tab_moves_on_from_an_area_clicked_in_a_scroll_area() {
    let mut ui = Ui::new((), |()| {
        column![
            scroll_area(column![
                code_block("pnpm add ai"),
                button("Next").on_press("next"),
                text("Docs").height(400),
            ])
            .height(200),
            button("After").on_press("after"),
        ]
        .into()
    });

    ui.click("pnpm add ai");
    ui.tab();
    ui.focused();
    ui.tap(Named::Enter);
    ui.tab();
    ui.focused();
    ui.tap(Named::Enter);
    assert_eq!(ui.messages, ["next", "after"]);
}

#[test]
fn the_press_of_a_floating_action_is_not_one_of_the_code_under_it() {
    let mut ui = Ui::new((), |()| {
        column![
            code_block("pnpm add ai")
                .copy_button("copy", false)
                .floating_actions(true),
            button("After").on_press("after"),
        ]
        .into()
    });

    ui.tab();
    let copy = ui.focused();
    ui.move_to(copy.center());
    ui.send(iced_test::simulator::click());
    assert_eq!(ui.focused(), copy);
    ui.tab();
    assert!(ui.focused().width > 400.0, "the content");
    ui.tab();
    ui.tap(Named::Enter);
    assert_eq!(ui.messages, ["copy", "after"]);
}

/// A button, a roving group whose first control is its stop (like the
/// triggers of a menubar) and whose last two are disabled, the first one
/// focusable all the same (like a Base UI tab), and another button.
fn roving_group() -> Ui<(), &'static str> {
    fn control(label: &'static str, tab_stop: bool) -> Pressable<'static, &'static str> {
        Pressable::new(label)
            .on_press(label)
            .focusable(true)
            .tab_stop(tab_stop)
    }

    Ui::new((), |()| {
        let items = row![
            control("0", true),
            control("1", false),
            control("2", false),
            control("3", false),
            control("4", false)
                .disabled(true)
                .focusable_when_disabled(true),
            control("5", false).disabled(true),
        ];

        column![
            control("Before", true),
            roving(items).single_tab_stop(true),
            control("After", true),
        ]
        .into()
    })
}

/// The control that Enter presses: the focused one.
fn pressed(ui: &mut Ui<(), &'static str>) -> Option<&'static str> {
    ui.messages.clear();
    ui.tap(Named::Enter);
    ui.messages.pop()
}

#[test]
fn tab_reaches_the_stop_of_a_group_then_leaves_it() {
    let mut ui = roving_group();

    ui.tab();
    assert_eq!(pressed(&mut ui), Some("Before"));
    ui.tab();
    assert_eq!(pressed(&mut ui), Some("0"));
    ui.tab();
    assert_eq!(pressed(&mut ui), Some("After"));
    ui.shift_tab();
    assert_eq!(pressed(&mut ui), Some("0"));
}

#[test]
fn tab_and_shift_tab_leave_a_group_from_any_of_its_controls() {
    let mut ui = roving_group();

    ui.tab();
    ui.tab();
    ui.tap(Named::ArrowRight);
    assert_eq!(pressed(&mut ui), Some("1"));
    ui.tab();
    assert_eq!(pressed(&mut ui), Some("After"));

    let mut ui = roving_group();

    ui.tab();
    ui.tab();
    for _ in 0..3 {
        ui.tap(Named::ArrowRight);
    }
    assert_eq!(pressed(&mut ui), Some("3"));
    ui.shift_tab();
    assert_eq!(pressed(&mut ui), Some("Before"));
}

#[test]
fn the_arrows_reach_a_control_focusable_when_disabled() {
    let mut ui = roving_group();

    ui.tab();
    ui.tab();
    // Backwards from the first one, past "5", onto "4", which Enter does
    // not press.
    ui.tap(Named::ArrowLeft);
    assert_eq!(pressed(&mut ui), None);
    ui.tap(Named::ArrowLeft);
    assert_eq!(pressed(&mut ui), Some("3"));

    // Forwards from "4", past "5", around to the first one.
    ui.tap(Named::ArrowRight);
    ui.tap(Named::ArrowRight);
    assert_eq!(pressed(&mut ui), Some("0"));
}
