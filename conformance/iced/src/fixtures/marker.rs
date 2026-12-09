use super::Fixture;
use crate::store::Msg;
use iced::advanced::Widget as _;

use shadcn_iced::marker::{Variant, marker};
use shadcn_iced::prelude::lucide;

use iced::widget::{column, container};
use iced::{Element, Fill};

/// `w-full max-w-sm`
fn sm(content: Element<'_, Msg>) -> Element<'_, Msg> {
    container(content)
        .width(Fill)
        .width(iced::Length::Fit.max(384))
        ._boxed()
}

pub fn get(id: &str) -> Option<Fixture> {
    Some(match id {
        "variants" => Fixture::new(|_| {
            sm(column![
                iced::Element::from(marker("A default marker for inline notes.")),
                iced::Element::from(marker("A separator marker").variant(Variant::Separator)),
                iced::Element::from(
                    marker("A border marker for row boundaries.").variant(Variant::Border)
                ),
            ]
            .spacing(32)
            ._boxed())
        }),
        "with-icon" => Fixture::new(|_| {
            sm(column![
                iced::Element::from(marker("Switched to a new branch").icon(lucide::GIT_BRANCH)),
                iced::Element::from(marker("Thinking...").spinner()),
                iced::Element::from(
                    marker("Explored 4 files")
                        .icon(lucide::SEARCH)
                        .variant(Variant::Separator)
                ),
            ]
            .spacing(32)
            ._boxed())
        }),
        _ => return None,
    })
}
