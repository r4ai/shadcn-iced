//! `shadcn_iced::message_scroller::scroll_to_end` brings the newest message
//! into view, from a scroller anchored at the bottom.
mod common;

use common::Ui;
use iced::Point;
use iced::futures::{StreamExt, executor::block_on};
use iced::widget::{Id, text};
use iced_test::runtime::{Action, task};
use iced_test::selector::Candidate;
use shadcn_iced::message_scroller::{message_scroller, scroll_to_end};

const ID: &str = "chat";

#[test]
fn scroll_to_end_shows_the_newest_message() {
    let mut ui = Ui::<_, ()>::new((), |()| {
        message_scroller((0..80).map(|line| text(format!("Message {line}")).into()))
            .id(ID)
            .into()
    });
    // How far down the content is scrolled, and how far it can be.
    let offsets = |candidate: Candidate<'_>| match candidate {
        Candidate::Scrollable {
            id,
            bounds,
            content_bounds,
            translation,
            ..
        } if id == Some(&Id::new(ID)) => {
            Some((translation.y, content_bounds.height - bounds.height))
        }
        _ => None,
    };

    let (scrolled, max) = ui.find_all(offsets)[0];
    assert!(max > 400.0, "the messages overflow: {max}");
    assert!((scrolled - max).abs() < 1.0, "{scrolled} of {max}");

    ui.move_to(Point::new(200.0, 150.0));
    ui.wheel(400.0);
    let (scrolled, _) = ui.find_all(offsets)[0];
    assert!(scrolled < max, "scrolled up: {scrolled} of {max}");

    // Run like the runtime does.
    let actions = task::into_stream(scroll_to_end::<()>(ID)).expect("an operation");
    for action in block_on(actions.collect::<Vec<_>>()) {
        if let Action::Widget(operation) = action {
            ui.operate(operation);
        }
    }
    let (scrolled, max) = ui.find_all(offsets)[0];
    assert!((scrolled - max).abs() < 1.0, "{scrolled} of {max}");
}
