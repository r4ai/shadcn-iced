use super::Fixture;
use crate::store::Msg;
use iced::advanced::Widget as _;

use shadcn_iced::bubble::{Align, Side, Variant, bubble, bubble_group};

use iced::widget::{column, container, text};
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
                iced::Element::from(bubble("This is the default variant.")),
                iced::Element::from(
                    bubble("This is the secondary variant.")
                        .variant(Variant::Secondary)
                        .align(Align::End)
                ),
                iced::Element::from(bubble("This is the muted variant.").variant(Variant::Muted)),
                iced::Element::from(
                    bubble("This is the tinted variant.")
                        .variant(Variant::Tinted)
                        .align(Align::End)
                ),
                iced::Element::from(
                    bubble("This is the outline variant.").variant(Variant::Outline)
                ),
                iced::Element::from(
                    bubble("This is the destructive variant.")
                        .variant(Variant::Destructive)
                        .align(Align::End)
                ),
                iced::Element::from(bubble("This is the ghost variant.").variant(Variant::Ghost)),
            ]
            .spacing(16)
            ._boxed())
        }),
        "group-and-reactions" => Fixture::new(|_| {
            sm(column![
                bubble_group([
                    bubble("Hey! Want to see chat bubbles?")
                        .variant(Variant::Muted)
                        .into(),
                    bubble("I can group messages and keep them easy to scan.")
                        .variant(Variant::Muted)
                        .reactions("👍")
                        .into(),
                ]),
                iced::Element::from(
                    bubble("Tests passed on the first try.")
                        .align(Align::End)
                        .reactions("🎉 👏")
                        .reactions_side(Side::Top)
                        .reactions_align(Align::Start)
                ),
                iced::Element::from(
                    bubble("Find the bug and fix it.")
                        .align(Align::End)
                        .reactions("👀")
                        .reactions_align(Align::Start)
                ),
            ]
            .spacing(32)
            ._boxed())
        }),
        "button" => Fixture::new(|store| {
            sm(column![
                bubble_group([
                    bubble("I forgot my password")
                        .variant(Variant::Tinted)
                        .align(Align::End)
                        .on_press(Msg::Toggle("picked"))
                        .into(),
                    bubble("Something else. Talk to a human.")
                        .variant(Variant::Tinted)
                        .align(Align::End)
                        .on_press(Msg::Noop)
                        .into(),
                ]),
                text(if store.bool("picked") {
                    "Picked"
                } else {
                    "Nothing picked"
                })
                .size(14),
            ]
            .spacing(16)
            ._boxed())
        }),
        _ => return None,
    })
}
