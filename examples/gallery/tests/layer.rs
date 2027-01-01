//! The content of a `shadcn_iced::primitive::layer`.
mod common;

use common::Ui;
use iced::Point;
use iced::keyboard::key::Named;
use iced::widget::{column, scrollable, text};
use iced_test::selector::is_focused;
use shadcn_iced::code_block::code_block;
use shadcn_iced::primitive::layer;

/// Like the content of Radix, which is unmounted.
#[test]
fn a_layer_opened_again_starts_its_content_over() {
    let mut ui = Ui::new(true, |open| {
        let lines = column((0..50).map(|line| text(format!("Line {line}")).into()));
        let content = scrollable(lines)
            .height(100)
            .width(200)
            .on_scroll(|viewport| viewport.absolute_offset().y);

        layer(text("Page"), content, *open).into()
    });

    ui.redraw();
    ui.move_to(Point::new(400.0, 300.0));
    ui.wheel(-60.0);
    let first = ui.messages.pop();
    assert!(first > Some(0.0), "scrolled down: {first:?}");
    ui.wheel(-1200.0);

    ui.state = false;
    ui.redraw();
    ui.state = true;
    ui.redraw();
    ui.messages.clear();
    ui.wheel(-60.0);
    assert_eq!(ui.messages.pop(), first, "from the top again");
}

/// Like `:focus-visible`: opened with the mouse, the focus is not shown
/// until a key is pressed.
#[test]
fn an_area_focused_as_its_layer_opens_shows_it_only_after_the_keyboard() {
    // To the focus operations, an area is focused while its focus is visible.
    let mut ui: Ui<_, ()> = Ui::new(false, |open| {
        layer(text("Page"), code_block("pnpm add ai"), *open).into()
    });

    ui.redraw();
    ui.click("Page");
    ui.state = true;
    ui.redraw();
    ui.redraw();
    assert_eq!(ui.find_all(is_focused()).len(), 0, "not shown");
    ui.tap(Named::PageDown);
    ui.focused();
}
