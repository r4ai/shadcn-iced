//! The layout of the keys.

use iced::widget::{row, text};
use iced_test::simulator::Simulator;
use shadcn_iced::kbd::kbd;

/// A key one narrow character long is still 20px wide (`min-w-5`).
#[test]
fn a_key_is_at_least_20px_wide() {
    let mut ui: Simulator<'_, ()> = Simulator::with_size(
        iced::Settings::default(),
        (400.0, 100.0),
        row![kbd("^"), text("after")],
    );

    let after = ui
        .find("after")
        .expect("the text after the key")
        .visible_bounds()
        .expect("visible");

    assert!(after.x >= 20.0, "the key is {}px wide", after.x);
}
