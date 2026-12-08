//! A small inline annotation in a conversation: a date, a status, an event.
//!
//! Port of <https://ui.shadcn.com/docs/components/marker>.
//!
//! ```no_run
//! # use shadcn_iced::marker::{marker, Variant};
//! # fn view<'a>() -> iced::Element<'a, ()> {
//! marker("Today").variant(Variant::Separator)._boxed()
//! # }
//! ```
use shadcn_iced_core::icon::Icon;
use shadcn_iced_core::{Element, style, tokens};

use iced::widget::{Column, Row, container, rule, text};
use iced::advanced::Widget as _;
use iced::Renderer;
use iced::{Alignment, Length, Padding, Theme};

/// The visual style of a [`Marker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Variant {
    /// Muted text, optionally with an icon.
    #[default]
    Default,
    /// Centered text between two lines.
    Separator,
    /// Text above a bottom border (`border-b pb-2`).
    Border,
}

enum Leading {
    None,
    Icon(Icon),
    Spinner,
}

/// A marker. See the [module documentation](self).
pub struct Marker {
    label: String,
    leading: Leading,
    variant: Variant,
    vertical: bool,
}

/// Creates a [`Marker`] (`MarkerContent`).
pub fn marker(label: impl Into<String>) -> Marker {
    Marker {
        label: label.into(),
        leading: Leading::None,
        variant: Variant::Default,
        vertical: false,
    }
}

impl Marker {
    /// Sets the icon (`MarkerIcon`, `size-4`).
    pub fn icon(mut self, icon: Icon) -> Self {
        self.leading = Leading::Icon(icon);
        self
    }

    /// Shows a spinner as icon, for a status (`role="status"`).
    pub fn spinner(mut self) -> Self {
        self.leading = Leading::Spinner;
        self
    }

    /// Sets the variant.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Stacks the icon above the content (`flex-col`).
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }
}

fn muted(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(tokens(theme).palette.muted_foreground),
    selection: None,
    }
}

/// `h-px flex-1 bg-border`
fn line<'a, Message: 'a>() -> Element<'a, Message> {
    rule::horizontal(1)
        .style(|theme: &Theme| rule::Style {
            color: tokens(theme).palette.border,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        })
        ._boxed()
}

impl<'a, Message: 'a> From<Marker> for Element<'a, Message> {
    fn from(marker: Marker) -> Self {
        let separator = marker.variant == Variant::Separator;

        let icon: Option<Element<'a, Message>> = match marker.leading {
            Leading::None => None,
            Leading::Icon(icon) => Some(icon.sized(16).style(muted)._boxed()),
            Leading::Spinner => Some(super::spinner::spinner().size(16.0).into()),
        };

        // `text-sm text-muted-foreground min-h-4`
        let label = text(marker.label)
            .size(style::text::SM)
            .line_height(style::text::leading(style::text::SM))
            .style(muted);
        let label: Element<'a, Message> = if separator {
            // `flex-none text-center`
            label.wrapping(text::Wrapping::None)._boxed()
        } else if marker.vertical {
            label.center()._boxed()
        } else {
            label.width(Length::Fill)._boxed()
        };

        if marker.vertical {
            let mut children: Vec<Element<'a, Message>> = Vec::new();
            if let Some(icon) = icon {
                children.push(icon);
            }
            children.push(label);
            return container(
                Column::with_children(children)
                    .spacing(8)
                    .align_x(Alignment::Center),
            )
            .center_x(Length::Fill)
            ._boxed();
        }

        // `gap-2`, and `before:mr-1 after:ml-1` around the lines.
        let mut row_children: Vec<Element<'a, Message>> = Vec::new();
        if separator {
            row_children.push(
                container(line())
                    .padding(Padding::ZERO.right(4))
                    ._boxed(),
            );
        }
        if let Some(icon) = icon {
            row_children.push(icon);
        }
        row_children.push(label);
        if separator {
            row_children.push(
                container(line())
                    .padding(Padding::ZERO.left(4))
                    ._boxed(),
            );
        }
        let row = Row::with_children(row_children)
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Length::Fill);

        match marker.variant {
            Variant::Border => Column::with_children(vec![
                container(row)
                    .padding(Padding::ZERO.bottom(8))
                    ._boxed(),
                line(),
            ])
            .width(Length::Fill)
            ._boxed(),
            _ => row._boxed(),
        }
    }
}