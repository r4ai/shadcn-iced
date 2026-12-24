use super::Fixture;
use crate::store::Msg;
use iced::advanced::Widget as _;

use shadcn_iced::attachment::attachment;
use shadcn_iced::bubble::{Align, Variant, bubble};
use shadcn_iced::button::{Size, Variant as ButtonVariant, icon_button};
use shadcn_iced::message::message;
use shadcn_iced::prelude::lucide;

use iced::widget::{column, container, row};
use iced::{Element, Fill};

/// `w-full max-w-sm`
fn sm(content: Element<'_, Msg>) -> Element<'_, Msg> {
    container(content)
        .width(Fill)
        .width(iced::Length::Fit.max(384))
        ._boxed()
}

fn ghost(icon: shadcn_iced::Icon) -> Element<'static, Msg> {
    icon_button(icon)
        .variant(ButtonVariant::Ghost)
        .size(Size::Icon)
        .on_press(Msg::Noop)
        .into()
}

pub fn get(id: &str) -> Option<Fixture> {
    Some(match id {
        "conversation" => Fixture::new(|_| {
            sm(column![
                iced::Element::from(
                    message()
                        .align(Align::End)
                        .avatar(shadcn_iced::avatar::avatar("ME"))
                        .bubble(bubble("Deploying to prod real quick."))
                ),
                iced::Element::from(
                    message()
                        .avatar(shadcn_iced::avatar::avatar("R"))
                        .bubble(bubble("It's 4:55 PM. On a Friday.").variant(Variant::Muted))
                ),
                iced::Element::from(
                    message()
                        .align(Align::End)
                        .avatar(shadcn_iced::avatar::avatar("ME"))
                        .bubble(bubble("It's a one-line change."))
                        .footer("Delivered")
                ),
            ]
            .spacing(24)
            ._boxed())
        }),
        "header-footer" => Fixture::new(|_| {
            sm(column![
                iced::Element::from(
                    message()
                        .header("Olivia")
                        .bubble(bubble("I already checked the logs.").variant(Variant::Muted))
                ),
                iced::Element::from(
                    message()
                        .align(Align::End)
                        .bubble(bubble("Send the report to the team."))
                        .footer("Read Yesterday")
                ),
            ]
            .spacing(32)
            ._boxed())
        }),
        "actions" => Fixture::new(|_| {
            sm(column![iced::Element::from(
                message()
                    .bubble(
                        bubble("The install failure is in the workspace package.")
                            .variant(Variant::Muted)
                    )
                    .footer_content(
                        row![
                            ghost(lucide::COPY),
                            ghost(lucide::THUMBS_UP),
                            ghost(lucide::THUMBS_DOWN),
                        ]
                        ._boxed()
                    ),
            ),]
            .spacing(32)
            ._boxed())
        }),
        "attachment" => Fixture::new(|_| {
            sm(message()
                .align(Align::End)
                .push(
                    attachment("quarterly-report.pdf")
                        .icon(lucide::FILE_TEXT)
                        .description("PDF · 2.4 MB"),
                )
                .bubble(bubble("Here is the report you asked for."))
                .into())
        }),
        _ => return None,
    })
}
