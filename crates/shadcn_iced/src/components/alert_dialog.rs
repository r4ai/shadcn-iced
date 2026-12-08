//! A modal dialog that interrupts the user with important content and
//! expects a response.
//!
//! Port of <https://ui.shadcn.com/docs/components/alert-dialog>. Unlike a
//! [`dialog`](super::dialog), it cannot be dismissed by clicking outside.
//!
//! ```no_run
//! # use shadcn_iced::button::{button, Variant};
//! # use shadcn_iced::alert_dialog::alert_dialog;
//! # #[derive(Clone)] enum Message { Open, Cancel, Delete }
//! # fn view<'a>(open: bool) -> iced::Element<'a, Message> {
//! alert_dialog(iced::Element::from(button("Show Dialog").variant(Variant::Outline).on_press(Message::Open)), open)
//!     .title("Are you absolutely sure?")
//!     .description("This action cannot be undone.")
//!     .cancel("Cancel", Message::Cancel)
//!     .action("Continue", Message::Delete)
//!     .into()
//! # }
//! ```
use super::button::{Variant, button};

use shadcn_iced_core::icon::Icon;
use shadcn_iced_core::primitive::layer::auto_focus;
use shadcn_iced_core::primitive::{Breakpoint, Layer};
use shadcn_iced_core::{Element, tokens};

use iced::widget::{Column, Row, container, space};
use iced::advanced::Widget as _;
use iced::Renderer;
use iced::{Alignment, Background, Length, Padding, Theme, border};

/// The size of an [`AlertDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Size {
    /// `sm:max-w-sm`, left-aligned content and buttons on the right.
    #[default]
    Default,
    /// `max-w-xs`, centered content and two full-width buttons
    /// (`grid-cols-2`).
    Sm,
}

/// An alert dialog. See the [module documentation](self).
pub struct AlertDialog<'a, Message> {
    base: Element<'a, Message>,
    open: bool,
    title: Option<String>,
    description: Option<String>,
    media: Option<Icon>,
    cancel: Option<(String, Message)>,
    action: Option<(String, Message, Variant)>,
    size: Size,
}

/// Creates an [`AlertDialog`] shown over the whole window when `open`.
pub fn alert_dialog<'a, Message: Clone + 'a>(
    base: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    open: bool,
) -> AlertDialog<'a, Message> {
    AlertDialog {
        base: base._boxed(),
        open,
        title: None,
        description: None,
        media: None,
        cancel: None,
        action: None,
        size: Size::Default,
    }
}

impl<'a, Message: Clone + 'a> AlertDialog<'a, Message> {
    /// Sets the title (`text-base font-medium`).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the description (`text-sm text-muted-foreground`).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Shows an icon in a muted square (`AlertDialogMedia`): next to the
    /// title in the default size, above it in the small size.
    pub fn media(mut self, icon: Icon) -> Self {
        self.media = Some(icon);
        self
    }

    /// Sets the cancel button, which also handles <kbd>Escape</kbd>.
    pub fn cancel(mut self, label: impl Into<String>, message: Message) -> Self {
        self.cancel = Some((label.into(), message));
        self
    }

    /// Sets the action button.
    pub fn action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.action = Some((label.into(), message, Variant::Default));
        self
    }

    /// Sets a destructive action button.
    pub fn destructive_action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.action = Some((label.into(), message, Variant::Destructive));
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

impl<'a, Message: Clone + 'a> From<AlertDialog<'a, Message>> for Element<'a, Message> {
    fn from(alert: AlertDialog<'a, Message>) -> Self {
        let small = alert.size == Size::Sm;
        let on_cancel = alert.cancel.as_ref().map(|(_, message)| message.clone());
        let sm = Breakpoint::sm();

        // Below `sm`, the default size looks like the small one, but for its
        // footer.
        let content = |centered: bool, footer: Footer| {
            Column::with_children([
                container(header(
                    alert.title.clone(),
                    alert.description.clone(),
                    alert.media,
                    centered,
                ))
                .padding(16)
                .width(Length::Fill)
                ._boxed(),
                super::dialog::footer_band(buttons(
                    alert.cancel.clone(),
                    alert.action.clone(),
                    footer,
                )),
            ])
            .width(Length::Fill)
        };

        let (content, wide, narrow): (Element<'a, Message>, _, _) = if small {
            // `max-w-xs`
            (content(true, Footer::Grid)._boxed(), 320.0, 320.0)
        } else {
            // `max-w-xs sm:max-w-sm`
            (
                sm.either(content(false, Footer::Row), content(true, Footer::Stack))
                    ._boxed(),
                384.0,
                320.0,
            )
        };

        let panel = super::dialog::responsive_surface(content, &sm, wide, narrow);

        Layer::new(alert.base, panel, alert.open)
            .padding(Padding::new(super::dialog::LAYER_PADDING))
            .backdrop_with(super::dialog::backdrop)
            .on_dismiss_maybe(on_cancel)
            .dismiss_on_backdrop(false)
            ._boxed()
    }
}

/// The header of an alert dialog: the media, the title and the description,
/// `gap-1.5`, centered (`place-items-center text-center`) or not.
fn header<'a, Message: 'a>(
    title: Option<String>,
    description: Option<String>,
    media: Option<Icon>,
    centered: bool,
) -> Element<'a, Message> {
    // `bg-muted size-10 rounded-md *:[svg]:size-6`
    let media = media.map(|icon| {
        container(icon.sized(24)).center(40).style(|theme: &Theme| {
            let t = tokens(theme);
            container::Style {
                background: Some(Background::Color(t.palette.muted)),
                text_color: Some(t.palette.foreground),
                border: border::rounded(t.radius_md()),
                ..container::Style::default()
            }
        })
    });

    let mut text_children: Vec<Element<'a, Message>> = Vec::new();
    if let Some(title) = title {
        text_children.push(super::dialog::title_text(title)._boxed());
    }
    // `text-balance` (`md:text-pretty` on wide screens)
    if let Some(description) = description {
        text_children.push(super::dialog::balanced_description(
            description,
            centered,
        ));
    }
    let text = Column::with_children(text_children)
        .spacing(6)
        .align_x(if centered {
            Alignment::Center
        } else {
            Alignment::Start
        })
        .width(Length::Fill);

    match media {
        // `mb-2` under the media, then `gap-1.5`.
        Some(media) => {
            if centered {
                Column::with_children([media._boxed(), text._boxed()])
                    .spacing(14)
                    .align_x(Alignment::Center)
                    .width(Length::Fill)
                    ._boxed()
            } else {
                // `row-span-2 gap-x-4`
                Row::with_children([media._boxed(), text._boxed()])
                    .spacing(16)
                    .width(Length::Fill)
                    ._boxed()
            }
        }
        None => text._boxed(),
    }
}

/// The layout of the buttons of an alert dialog.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Footer {
    /// `sm:flex-row sm:justify-end`
    Row,
    /// `flex-col-reverse`: the action above the cancel button, both
    /// filling the footer.
    Stack,
    /// `grid grid-cols-2`, in the small size.
    Grid,
}

/// The buttons of an alert dialog, `gap-2` apart.
fn buttons<'a, Message: Clone + 'a>(
    cancel: Option<(String, Message)>,
    action: Option<(String, Message, Variant)>,
    footer: Footer,
) -> Element<'a, Message> {
    let fill = footer != Footer::Row;

    // Like Radix, the alert dialog focuses its cancel button when it opens,
    // so that a key press does not confirm the action by accident.
    let cancel = cancel.map(|(label, message)| -> Element<'a, Message> {
        let button = button(label).variant(Variant::Outline).on_press(message);
        let button = if fill {
            button.width(Length::Fill)
        } else {
            button
        };

        auto_focus(Element::from(button))._boxed()
    });

    let action = action.map(|(label, message, variant)| -> Element<'a, Message> {
        let button = button(label).variant(variant).on_press(message);
        let button = if fill {
            button.width(Length::Fill)
        } else {
            button
        };

        Element::from(button)
    });

    match footer {
        Footer::Row => {
            let mut children: Vec<Element<'a, Message>> =
                vec![space::horizontal()._boxed()];
            if let Some(cancel) = cancel {
                children.push(cancel);
            }
            if let Some(action) = action {
                children.push(action);
            }
            Row::with_children(children)
                .spacing(8)
                .width(Length::Fill)
                ._boxed()
        }
        Footer::Grid => {
            let mut children: Vec<Element<'a, Message>> = Vec::new();
            if let Some(cancel) = cancel {
                children.push(cancel);
            }
            if let Some(action) = action {
                children.push(action);
            }
            Row::with_children(children)
                .spacing(8)
                .width(Length::Fill)
                ._boxed()
        }
        Footer::Stack => {
            let mut children: Vec<Element<'a, Message>> = Vec::new();
            if let Some(action) = action {
                children.push(action);
            }
            if let Some(cancel) = cancel {
                children.push(cancel);
            }
            Column::with_children(children)
                .spacing(8)
                .width(Length::Fill)
                ._boxed()
        }
    }
}