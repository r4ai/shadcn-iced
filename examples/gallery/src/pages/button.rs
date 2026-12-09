use super::{DemoMessage, Page};
use crate::{Gallery, Message, example};
use iced::advanced::Widget as _;

use shadcn_iced::button::{Button, Size, Variant, button, icon_button};
use shadcn_iced::prelude::{lucide, spinner};
use shadcn_iced::theme::alpha;

use iced::widget::{column, row, text};
use iced::{Center, Color, Element, Theme};

pub const PAGE: Page = Page {
    id: "button",
    title: "Button",
    description: "Displays a button or a component that looks like a button.",
    view,
};

/// A disabled button with a spinner (`<Spinner data-icon="inline-start" />`).
fn loading<'a>(
    label: &'a str,
    variant: Variant,
    trailing: bool,
    color: fn(&Theme) -> Color,
) -> Button<'a, Message> {
    let spinner = spinner().style(color);
    let label = text(label).size(14).font(shadcn_iced::font::medium());

    let content = if trailing {
        row![label, iced::Element::from(spinner)]
    } else {
        row![iced::Element::from(spinner), label]
    };

    Button::new(content.spacing(6).align_y(Center))
        .variant(variant)
        .disabled(true)
}

fn view(_gallery: &Gallery) -> Element<'_, Message> {
    let click = Message::Demo(DemoMessage::Clicked);

    let pair = |label, size, icon_size| {
        row![
            iced::Element::from(
                button(label)
                    .size(size)
                    .variant(Variant::Outline)
                    .on_press(click.clone())
            ),
            iced::Element::from(
                icon_button(lucide::ARROW_UP_RIGHT)
                    .size(icon_size)
                    .variant(Variant::Outline)
                    .on_press(click.clone())
            ),
        ]
        .spacing(8)
    };

    column![
        example(
            "Demo",
            row![
                iced::Element::from(
                    button("Button")
                        .variant(Variant::Outline)
                        .on_press(click.clone())
                ),
                iced::Element::from(
                    icon_button(lucide::ARROW_UP)
                        .variant(Variant::Outline)
                        .on_press(click.clone())
                ),
            ]
            .spacing(8)
            .align_y(Center)
            ._boxed()
        ),
        example(
            "Size",
            row![
                pair("Extra Small", Size::Xs, Size::IconXs),
                pair("Small", Size::Sm, Size::IconSm),
                pair("Default", Size::Default, Size::Icon),
                pair("Large", Size::Lg, Size::IconLg),
            ]
            .spacing(32)
            .wrap()
            ._boxed()
        ),
        example(
            "Variants",
            row![
                iced::Element::from(button("Button").on_press(click.clone())),
                iced::Element::from(
                    button("Outline")
                        .variant(Variant::Outline)
                        .on_press(click.clone())
                ),
                iced::Element::from(
                    button("Secondary")
                        .variant(Variant::Secondary)
                        .on_press(click.clone())
                ),
                iced::Element::from(
                    button("Ghost")
                        .variant(Variant::Ghost)
                        .on_press(click.clone())
                ),
                iced::Element::from(
                    button("Destructive")
                        .variant(Variant::Destructive)
                        .on_press(click.clone())
                ),
                iced::Element::from(
                    button("Link")
                        .variant(Variant::Link)
                        .on_press(click.clone())
                ),
            ]
            .spacing(8)
            .align_y(Center)
            .wrap()
            ._boxed()
        ),
        example(
            "Icon",
            icon_button(lucide::CIRCLE_FADING_ARROW_UP)
                .variant(Variant::Outline)
                .on_press(click.clone())
        ),
        example(
            "With Icon",
            row![
                iced::Element::from(
                    button("New Branch")
                        .icon(lucide::GIT_BRANCH)
                        .variant(Variant::Outline)
                        .on_press(click.clone())
                ),
                iced::Element::from(
                    button("Fork")
                        .trailing_icon(lucide::GIT_FORK)
                        .variant(Variant::Outline)
                        .on_press(click.clone())
                ),
            ]
            .spacing(8)
            ._boxed()
        ),
        example(
            "Rounded",
            row![
                iced::Element::from(button("Get Started").rounded(true).on_press(click.clone())),
                iced::Element::from(
                    icon_button(lucide::ARROW_UP)
                        .variant(Variant::Outline)
                        .rounded(true)
                        .on_press(click.clone())
                ),
            ]
            .spacing(8)
            ._boxed()
        ),
        example(
            "Spinner",
            row![
                // `disabled:opacity-50`
                iced::Element::from(loading("Generating", Variant::Outline, false, |theme| {
                    alpha(shadcn_iced::tokens(theme).palette.foreground, 0.5)
                })),
                iced::Element::from(loading("Downloading", Variant::Secondary, true, |theme| {
                    alpha(shadcn_iced::tokens(theme).palette.secondary_foreground, 0.5)
                })),
            ]
            .spacing(8)
            ._boxed()
        ),
    ]
    .spacing(24)
    ._boxed()
}
