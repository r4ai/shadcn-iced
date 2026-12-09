use super::Fixture;
use crate::store::Msg;
use iced::advanced::Widget as _;

use shadcn_iced::badge::{Badge, Variant, badge};
use shadcn_iced::prelude::lucide;

use iced::widget::row;

pub fn get(id: &str) -> Option<Fixture> {
    Some(match id {
        "variants" => Fixture::new(|_| {
            row![
                iced::Element::from(variant("Default", Variant::Default)),
                iced::Element::from(variant("Secondary", Variant::Secondary)),
                iced::Element::from(variant("Destructive", Variant::Destructive)),
                iced::Element::from(variant("Outline", Variant::Outline)),
                iced::Element::from(variant("Ghost", Variant::Ghost)),
                iced::Element::from(variant("Link", Variant::Link)),
            ]
            .spacing(8)
            ._boxed()
        }),
        "with-icon" => Fixture::new(|_| {
            row![
                iced::Element::from(
                    variant("Verified", Variant::Secondary).icon(lucide::BADGE_CHECK)
                ),
                iced::Element::from(variant("Bookmark", Variant::Outline).icon(lucide::BOOKMARK)),
            ]
            .spacing(8)
            ._boxed()
        }),
        "link" => Fixture::new(|_| {
            variant("Open Link", Variant::Default)
                .trailing_icon(lucide::ARROW_UP_RIGHT)
                .on_press(Msg::Noop)
                .into()
        }),
        _ => return None,
    })
}

fn variant(label: &str, variant: Variant) -> Badge<'_, Msg> {
    badge(label).variant(variant)
}
