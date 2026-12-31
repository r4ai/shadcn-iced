//! The content of a `shadcn_iced::primitive::layer`.
mod common;

use common::Ui;
use iced::Point;
use iced::widget::{column, scrollable, text};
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
