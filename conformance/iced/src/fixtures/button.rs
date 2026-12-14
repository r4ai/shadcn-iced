use super::Fixture;
use crate::store::Msg;
use iced::advanced::Widget as _;

use shadcn_iced::button::{Size, Variant, button, icon_button};
use shadcn_iced::prelude::lucide;

use iced::Center;
use iced::widget::row;

pub fn get(id: &str) -> Option<Fixture> {
    Some(match id {
        "default" => Fixture::new(|_| button("Button").on_press(Msg::Noop).into()),
        "secondary" => Fixture::new(|_| variant("Secondary", Variant::Secondary)),
        "destructive" => Fixture::new(|_| variant("Destructive", Variant::Destructive)),
        "outline" => Fixture::new(|_| variant("Outline", Variant::Outline)),
        "ghost" => Fixture::new(|_| variant("Ghost", Variant::Ghost)),
        "link" => Fixture::new(|_| variant("Link", Variant::Link)),
        "sizes" => Fixture::new(|_| {
            let outline = |label, size| {
                button(label)
                    .variant(Variant::Outline)
                    .size(size)
                    .on_press(Msg::Noop)
            };

            row![
                iced::Element::from(outline("Extra Small", Size::Xs)),
                iced::Element::from(outline("Small", Size::Sm)),
                iced::Element::from(outline("Default", Size::Default)),
                iced::Element::from(outline("Large", Size::Lg)),
            ]
            .spacing(8)
            .align_y(Center)
            ._boxed()
        }),
        "icon-sizes" => Fixture::new(|_| {
            let outline = |size| {
                icon_button(lucide::ARROW_UP_RIGHT)
                    .variant(Variant::Outline)
                    .size(size)
                    .on_press(Msg::Noop)
            };

            row![
                iced::Element::from(outline(Size::IconXs)),
                iced::Element::from(outline(Size::IconSm)),
                iced::Element::from(outline(Size::Icon)),
                iced::Element::from(outline(Size::IconLg)),
            ]
            .spacing(8)
            .align_y(Center)
            ._boxed()
        }),
        "with-icon" => Fixture::new(|_| {
            row![
                iced::Element::from(
                    button("New Branch")
                        .variant(Variant::Outline)
                        .icon(lucide::GIT_BRANCH)
                        .on_press(Msg::Noop)
                ),
                iced::Element::from(
                    button("Send")
                        .trailing_icon(lucide::SEND)
                        .on_press(Msg::Noop)
                ),
            ]
            .spacing(8)
            .align_y(Center)
            ._boxed()
        }),
        "disabled" => Fixture::new(|_| {
            row![
                iced::Element::from(button("Disabled").disabled(true)),
                iced::Element::from(button("Outline").variant(Variant::Outline).disabled(true)),
            ]
            .spacing(8)
            .align_y(Center)
            ._boxed()
        }),
        "keyboard" => Fixture::new(|_| {
            row![
                iced::Element::from(button("Button").on_press(Msg::Noop)),
                iced::Element::from(
                    button("Outline")
                        .variant(Variant::Outline)
                        .on_press(Msg::Noop)
                ),
                iced::Element::from(
                    button("Destructive")
                        .variant(Variant::Destructive)
                        .on_press(Msg::Noop)
                ),
            ]
            .spacing(8)
            .align_y(Center)
            ._boxed()
        }),
        _ => return None,
    })
}

fn variant(label: &str, variant: Variant) -> iced::Element<'_, Msg> {
    button(label).variant(variant).on_press(Msg::Noop).into()
}
