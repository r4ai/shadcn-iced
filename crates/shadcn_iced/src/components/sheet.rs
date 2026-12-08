//! Extends the Dialog component to display content that complements the
//! main content of the screen.
//!
//! Port of <https://ui.shadcn.com/docs/components/sheet>.
//!
//! ```no_run
//! # use shadcn_iced::button::{button, Variant};
//! # use shadcn_iced::sheet::sheet;
//! # #[derive(Clone)] enum Message { Open, Close }
//! # fn view<'a>(open: bool) -> iced::Element<'a, Message> {
//! sheet(button("Open").variant(Variant::Outline).on_press(Message::Open), open)
//!     .title("Edit profile")
//!     .on_close(Message::Close)
//!     ._boxed()
//! # }
//! ```
use shadcn_iced_core::primitive::layer::{Animation, Edge};
use shadcn_iced_core::primitive::{Layer, box_shadow};
use shadcn_iced_core::{Element, style, tokens};

use iced::Renderer;
use iced::advanced::Widget as _;
use iced::advanced::Widget as _;
use iced::widget::{Column, Row, Stack, container, space};
use iced::{Background, Length, Theme};

/// The edge of the window a [`Sheet`] slides from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Side {
    /// From the top.
    Top,
    /// From the right.
    #[default]
    Right,
    /// From the bottom.
    Bottom,
    /// From the left.
    Left,
}

/// A sheet. See the [module documentation](self).
pub struct Sheet<'a, Message> {
    base: Element<'a, Message>,
    open: bool,
    side: Side,
    title: Option<String>,
    description: Option<String>,
    content: Vec<Element<'a, Message>>,
    footer: Option<Element<'a, Message>>,
    on_close: Option<Message>,
    close_button: bool,
    size: f32,
}

/// Creates a [`Sheet`] shown over the whole window when `open`.
pub fn sheet<'a, Message: Clone + 'a>(
    base: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    open: bool,
) -> Sheet<'a, Message> {
    Sheet {
        base: base._boxed(),
        open,
        side: Side::Right,
        title: None,
        description: None,
        content: Vec::new(),
        footer: None,
        on_close: None,
        close_button: true,
        size: 384.0,
    }
}

impl<'a, Message: Clone + 'a> Sheet<'a, Message> {
    /// Sets the side.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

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

    /// Appends content, padded with `px-4`.
    pub fn content(
        mut self,
        content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.content.push(content._boxed());
        self
    }

    /// Sets the footer (`mt-auto p-4`), pushed to the bottom.
    pub fn footer(
        mut self,
        footer: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.footer = Some(footer._boxed());
        self
    }

    /// Sets the message produced when the user closes the sheet.
    pub fn on_close(mut self, message: Message) -> Self {
        self.on_close = Some(message);
        self
    }

    /// Shows or hides the close button in the top-right corner.
    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    /// Sets the width of a left/right sheet. Defaults to `sm:max-w-sm`.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl<'a, Message: Clone + 'a> From<Sheet<'a, Message>> for Element<'a, Message> {
    fn from(sheet: Sheet<'a, Message>) -> Self {
        let vertical = matches!(sheet.side, Side::Left | Side::Right);

        // `gap-0.5 p-4`
        let header = (sheet.title.is_some() || sheet.description.is_some()).then(|| {
            let mut header_children: Vec<Element<'a, Message>> = Vec::new();
            if let Some(title) = sheet.title.map(super::dialog::title_text) {
                header_children.push(title._boxed());
            }
            if let Some(description) = sheet
                .description
                .map(|description| super::dialog::description_text(description, false))
            {
                header_children.push(description._boxed());
            }
            Column::with_children(header_children)
                .spacing(2)
                .padding(16)
                .width(Length::Fill)
        });

        // Content that fills the height (e.g. a scrollable) takes the room
        // left above the footer.
        // TODO(port): iced HEAD has no `size_hint()`; `size()` stands in
        // for the hint.
        let fills = sheet
            .content
            .iter()
            .any(|element| element.size().height.is_fill());

        let content = (!sheet.content.is_empty()).then(|| {
            Column::with_children(sheet.content.into_iter().map(|element| {
                container(element)
                    .padding([0, 16])
                    .width(Length::Fill)
                    ._boxed()
            }))
            .spacing(16)
        });

        let footer = sheet
            .footer
            .map(|footer| container(footer).padding(16).width(Length::Fill));

        // `flex flex-col gap-4`
        let mut body_children: Vec<Element<'a, Message>> = Vec::new();
        if let Some(header) = header {
            body_children.push(header._boxed());
        }
        if let Some(content) = content {
            body_children.push(content._boxed());
        }
        if vertical && !fills {
            body_children.push(space::vertical()._boxed());
        }
        if let Some(footer) = footer {
            body_children.push(footer._boxed());
        }
        let body = Column::with_children(body_children)
            .spacing(16)
            .width(Length::Fill)
            .height(if vertical {
                Length::Fill
            } else {
                Length::Shrink
            });

        let mut layer_children: Vec<Element<'a, Message>> = vec![body._boxed()];

        if sheet.close_button {
            // `absolute top-3 right-3`
            layer_children.push(
                container(super::dialog::close_button(sheet.on_close.clone()))
                    .padding(12)
                    .align_right(Length::Fill)
                    ._boxed(),
            );
        }
        let layers = Stack::with_children(layer_children);

        let side = sheet.side;

        // `border-l` (or the border of the inner edge).
        let edge = || {
            container(
                space()
                    .width(if vertical {
                        Length::Fixed(1.0)
                    } else {
                        Length::Fill
                    })
                    .height(if vertical {
                        Length::Fill
                    } else {
                        Length::Fixed(1.0)
                    }),
            )
            .style(|theme: &Theme| container::Style {
                background: Some(Background::Color(tokens(theme).palette.border)),
                ..container::Style::default()
            })
        };

        let framed: Element<'a, Message> = match side {
            Side::Right => Row::with_children(vec![edge()._boxed(), layers._boxed()])._boxed(),
            Side::Left => Row::with_children(vec![layers._boxed(), edge()._boxed()])._boxed(),
            Side::Bottom => Column::with_children(vec![edge()._boxed(), layers._boxed()])._boxed(),
            Side::Top => Column::with_children(vec![layers._boxed(), edge()._boxed()])._boxed(),
        };

        let panel = container(framed)
            .width(if vertical {
                Length::Fixed(sheet.size)
            } else {
                Length::Fill
            })
            .height(if vertical {
                Length::Fill
            } else {
                Length::Shrink
            })
            .style(move |theme: &Theme| {
                let t = tokens(theme);

                // `bg-popover text-popover-foreground`
                container::Style {
                    background: Some(Background::Color(t.palette.popover)),
                    text_color: Some(t.palette.popover_foreground),
                    ..container::Style::default()
                }
            });
        // `shadow-lg`
        let panel = box_shadow(panel, style::SHADOW_LG, |_| 0.0);

        let (align_x, align_y) = match side {
            Side::Top => (
                iced::alignment::Horizontal::Center,
                iced::alignment::Vertical::Top,
            ),
            Side::Right => (
                iced::alignment::Horizontal::Right,
                iced::alignment::Vertical::Center,
            ),
            Side::Bottom => (
                iced::alignment::Horizontal::Center,
                iced::alignment::Vertical::Bottom,
            ),
            Side::Left => (
                iced::alignment::Horizontal::Left,
                iced::alignment::Vertical::Center,
            ),
        };

        let edge = match side {
            Side::Top => Edge::Top,
            Side::Right => Edge::Right,
            Side::Bottom => Edge::Bottom,
            Side::Left => Edge::Left,
        };

        Layer::new(sheet.base, panel, sheet.open)
            .animation(Animation::SlideFade(edge))
            .align_x(align_x)
            .align_y(align_y)
            .backdrop_with(super::dialog::backdrop)
            .on_dismiss_maybe(sheet.on_close)
            ._boxed()
    }
}
