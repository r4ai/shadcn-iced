use super::Fixture;
use crate::store::{Msg, set};
use iced::advanced::Widget as _;

use shadcn_iced::checkbox::checkbox;
use shadcn_iced::input::input;
use shadcn_iced::label::{label, labelled};
use shadcn_iced::tokens;

use iced::widget::{column, row, text};
use iced::{Center, Theme};

pub fn get(id: &str) -> Option<Fixture> {
    Some(match id {
        // `htmlFor` associates the labels with their controls.
        "default" => Fixture::new(|store| {
            labelled(
                row![
                    iced::Element::from(checkbox(store.bool("checked")).on_toggle(set("checked"))),
                    label("Accept terms and conditions"),
                ]
                .spacing(12)
                .align_y(Center),
            )
            .into()
        }),
        "with-input" => Fixture::new(|store| {
            narrow({
                let value = store.str("email");

                column![
                    labelled(
                        column![
                            label("Email"),
                            iced::Element::from(input("Email", value).on_input(set("email")))
                        ]
                        .spacing(12)
                    ),
                    (!value.is_empty()).then(|| {
                        text(format!("Typed: {value}"))
                            .size(14)
                            .line_height(iced::Pixels(20.0))
                            .style(|theme: &Theme| text::Style {
                                selection: None,
                                color: Some(tokens(theme).palette.muted_foreground),
                            })
                    }),
                ]
                .spacing(12)
                ._boxed()
            })
        }),
        "disabled" => Fixture::new(|_| {
            labelled(
                row![
                    iced::Element::from(checkbox::<Msg>(false).disabled(true)),
                    label("Accept terms and conditions"),
                ]
                .spacing(12)
                .align_y(Center),
            )
            .into()
        }),
        _ => return None,
    })
}

/// The page of the fixture is 768px wide (the `md` breakpoint), in a `w-80`.
fn narrow(content: iced::Element<'_, Msg>) -> iced::Element<'_, Msg> {
    iced::widget::container(content).width(320)._boxed()
}
