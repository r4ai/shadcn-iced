//! Displays a card with header, content, and footer.
//!
//! Port of <https://ui.shadcn.com/docs/components/card>.
//!
//! ```no_run
//! # use shadcn_iced::card::card;
//! # use shadcn_iced::button::button;
//! # #[derive(Clone)] enum Message { Login }
//! # fn view<'a>() -> iced::Element<'a, Message> {
//! card()
//!     .title("Login to your account")
//!     .description("Enter your email below to login to your account")
//!     .content(iced::widget::text("..."))
//!     .footer(iced::Element::from(button("Login").on_press(Message::Login)))
//!     .width(360)
//!     .into()
//! # }
//! ```
use shadcn_iced_core::primitive::focus::{self, focus_within};
use shadcn_iced_core::theme::alpha;
use shadcn_iced_core::{Element, font, style, tokens};

use iced::Renderer;
use iced::advanced::Widget as _;
use iced::widget::{Column, Row, container, text};
use iced::{Background, Border, Length, Padding, Theme, border};

/// The size of a [`Card`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Size {
    /// `--card-spacing: --spacing(4)`
    #[default]
    Default,
    /// `--card-spacing: --spacing(3)`, with a `text-sm` title.
    Sm,
}

impl Size {
    /// The padding of the card and the gap between its sections
    /// (`--card-spacing`).
    pub fn spacing(self) -> f32 {
        match self {
            Size::Default => 16.0,
            Size::Sm => 12.0,
        }
    }
}

/// A card. See the [module documentation](self).
pub struct Card<'a, Message> {
    media: Option<Element<'a, Message>>,
    title: Option<Title<'a, Message>>,
    description: Option<Element<'a, Message>>,
    action: Option<Element<'a, Message>>,
    content: Vec<Element<'a, Message>>,
    footer: Option<Element<'a, Message>>,
    width: Length,
    size: Size,
    header_border: bool,
    content_padding: Option<Padding>,
}

enum Title<'a, Message> {
    Text(text::Fragment<'a>),
    Element(Element<'a, Message>),
}

/// Creates an empty [`Card`].
pub fn card<'a, Message: 'a>() -> Card<'a, Message> {
    Card {
        media: None,
        title: None,
        description: None,
        action: None,
        content: Vec::new(),
        footer: None,
        width: Length::Fill,
        size: Size::Default,
        header_border: false,
        content_padding: None,
    }
}

impl<'a, Message: 'a> Card<'a, Message> {
    /// Sets the title (`text-base leading-snug font-medium`, `text-sm` in
    /// small cards).
    pub fn title(mut self, title: impl text::IntoFragment<'a>) -> Self {
        self.title = Some(Title::Text(title.into_fragment()));
        self
    }

    /// Sets a custom title element.
    pub fn title_element(
        mut self,
        title: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.title = Some(Title::Element(title._boxed()));
        self
    }

    /// Sets the description (`text-sm text-muted-foreground`).
    pub fn description(mut self, description: impl text::IntoFragment<'a>) -> Self {
        self.description = Some(
            text(description)
                .size(style::text::SM)
                .line_height(iced::Pixels(20.0))
                .style(|theme: &Theme| text::Style {
                    color: Some(tokens(theme).palette.muted_foreground),
                    selection: None,
                })
                ._boxed(),
        );
        self
    }

    /// Sets a custom description element.
    pub fn description_element(
        mut self,
        description: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.description = Some(description._boxed());
        self
    }

    /// Sets an element displayed in the top-right corner of the header
    /// (`CardAction`).
    pub fn action(
        mut self,
        action: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.action = Some(action._boxed());
        self
    }

    /// Shows an edge-to-edge element, usually an image, at the top of the
    /// card (`has-[>img:first-child]:pt-0`).
    pub fn media(
        mut self,
        media: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.media = Some(media._boxed());
        self
    }

    /// Appends content to the body of the card.
    pub fn content(
        mut self,
        content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.content.push(content._boxed());
        self
    }

    /// Sets the footer (`border-t bg-muted/50`).
    pub fn footer(
        mut self,
        footer: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.footer = Some(footer._boxed());
        self
    }

    /// Separates the header from the content with a border
    /// (`CardHeader className="border-b"`).
    pub fn header_border(mut self, border: bool) -> Self {
        self.header_border = border;
        self
    }

    /// Replaces the padding of the content (`px-4`, `px-3` for
    /// [`Size::Sm`]), like a `className` with a padding on `CardContent`,
    /// e.g. `p-6`.
    pub fn content_padding(mut self, padding: impl Into<Padding>) -> Self {
        self.content_padding = Some(padding.into());
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the width. Cards fill the available width by default, like a
    /// block element.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

impl<'a, Message: 'a> From<Card<'a, Message>> for Element<'a, Message> {
    fn from(card: Card<'a, Message>) -> Self {
        let size = card.size;
        let spacing = size.spacing();
        let mut sections: Vec<Element<'a, Message>> = Vec::new();

        // Sections stretch to the card, unless the card shrinks to fit them.
        let inner = if card.width == Length::Shrink {
            Length::Shrink
        } else {
            Length::Fill
        };

        let has_media = card.media.is_some();

        if let Some(media) = card.media {
            sections.push(
                container(media)
                    .width(inner)
                    .clip(true)
                    .style(move |theme: &Theme| container::Style {
                        border: Border {
                            radius: border::radius(0)
                                .top_left(radius(theme))
                                .top_right(radius(theme)),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    })
                    ._boxed(),
            );
        }

        if card.title.is_some() || card.description.is_some() || card.action.is_some() {
            let title = card.title.map(|title| -> Element<'a, Message> {
                match title {
                    Title::Text(fragment) => {
                        let text_size = match size {
                            Size::Default => style::text::BASE,
                            Size::Sm => style::text::SM,
                        };

                        text(fragment)
                            .size(text_size)
                            // `cn-font-heading`
                            .font(font::heading(iced::font::Weight::Medium))
                            .line_height(1.375)
                            ._boxed()
                    }
                    Title::Element(element) => element,
                }
            });

            let mut title_children: Vec<Element<'a, Message>> = Vec::new();
            if let Some(title) = title {
                title_children.push(title);
            }
            if let Some(description) = card.description {
                title_children.push(description);
            }
            let titles = Column::with_children(title_children)
                .spacing(4)
                .width(inner);

            let mut header_children: Vec<Element<'a, Message>> = vec![titles._boxed()];
            if let Some(action) = card.action {
                header_children.push(action);
            }
            let header = Row::with_children(header_children).spacing(spacing);

            sections.push(
                container(header)
                    .padding(Padding {
                        bottom: if card.header_border { spacing } else { 0.0 },
                        ..Padding::from([0.0, spacing])
                    })
                    .width(inner)
                    ._boxed(),
            );

            if card.header_border {
                sections.push(super::separator::separator()._boxed());
            }
        }

        let content_padding = card
            .content_padding
            .unwrap_or(Padding::from([0.0, spacing]));

        for content in card.content {
            sections.push(
                container(content)
                    .padding(content_padding)
                    .width(inner)
                    ._boxed(),
            );
        }

        let has_footer = card.footer.is_some();

        if let Some(footer) = card.footer {
            sections.push(
                Column::with_children([
                    super::separator::separator()._boxed(),
                    container(footer)
                        .padding(spacing)
                        .width(inner)
                        .style(footer_style)
                        ._boxed(),
                ])
                .width(inner)
                ._boxed(),
            );
        }

        let surface = container(
            Column::with_children(sections)
                .spacing(spacing)
                .width(inner)
                .padding(Padding {
                    top: if has_media { 0.0 } else { spacing },
                    bottom: if has_footer { 0.0 } else { spacing },
                    ..Padding::ZERO
                }),
        )
        .width(card.width)
        .clip(true)
        .style(|theme: &Theme| container::Style {
            border: style::rounded(radius(theme)),
            ..self::style(theme)
        });

        // `ring-1 ring-foreground/10`, drawn outside of the card like CSS.
        focus_within(surface, |theme: &Theme, _| {
            let t = tokens(theme);

            focus::Style {
                ring: Some(focus::Ring {
                    color: alpha(t.palette.foreground, 0.1),
                    width: 1.0,
                    radius: t.radius_xl().into(),
                }),
                ..focus::Style::default()
            }
        })
        .width(card.width)
        ._boxed()
    }
}

/// The radius of a card (`rounded-xl`).
fn radius(theme: &Theme) -> f32 {
    tokens(theme).radius_xl()
}

/// The style of a card footer (`bg-muted/50 rounded-b-xl border-t`).
fn footer_style(theme: &Theme) -> container::Style {
    let t = tokens(theme);

    container::Style {
        background: Some(Background::Color(alpha(t.palette.muted, 0.5))),
        border: Border {
            radius: border::radius(0)
                .bottom_left(radius(theme))
                .bottom_right(radius(theme)),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// The style of a card (`bg-card text-card-foreground rounded-xl ring-1
/// ring-foreground/10`), with the ring drawn as a 1px border inside of the
/// bounds. Cards themselves draw their ring outside.
pub fn style(theme: &Theme) -> container::Style {
    let t = tokens(theme);

    container::Style {
        background: Some(Background::Color(t.palette.card)),
        text_color: Some(t.palette.card_foreground),
        border: style::ring_border(&t, t.radius_xl()),
        ..container::Style::default()
    }
}
