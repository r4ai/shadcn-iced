//! A window overlaid on either the primary window or another dialog window,
//! rendering the content underneath inert.
//!
//! Port of <https://ui.shadcn.com/docs/components/dialog>. Whether the
//! dialog is open lives in your state:
//!
//! ```no_run
//! # use shadcn_iced::button::{button, Variant};
//! # use shadcn_iced::dialog::dialog;
//! # #[derive(Clone)] enum Message { Open, Close }
//! # fn view<'a>(open: bool) -> iced::Element<'a, Message> {
//! dialog(iced::Element::from(button("Open Dialog").variant(Variant::Outline).on_press(Message::Open)), open)
//!     .title("Edit profile")
//!     .description("Make changes to your profile here.")
//!     .footer_buttons(|fill| {
//!         let save = button("Save changes").on_press(Message::Close);
//!         vec![if fill { save.width(iced::Fill) } else { save }.into()]
//!     })
//!     .on_close(Message::Close)
//!     .into()
//! # }
//! ```
use super::button::{Size, Variant, icon_button};

use shadcn_iced_core::icon::lucide;
use shadcn_iced_core::primitive::{Breakpoint, Layer};
use shadcn_iced_core::theme::alpha;
use shadcn_iced_core::{Element, font, style, tokens};

use iced::Renderer;
use iced::advanced::Widget as _;
use iced::widget::{Column, Row, Stack, container, space, text};
use iced::{Alignment, Background, Border, Color, Length, Padding, Theme, border};

/// A dialog. See the [module documentation](self).
pub struct Dialog<'a, Message> {
    base: Element<'a, Message>,
    open: bool,
    title: Option<String>,
    description: Option<String>,
    content: Vec<Element<'a, Message>>,
    footer: Option<Element<'a, Message>>,
    breakpoint: Breakpoint,
    on_close: Option<Message>,
    close_button: bool,
    width: f32,
    padding: f32,
}

/// Creates a [`Dialog`] shown over the whole window when `open`.
///
/// `base` is displayed as usual; it is typically the button that opens the
/// dialog, or the root of your view.
pub fn dialog<'a, Message: Clone + 'a>(
    base: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    open: bool,
) -> Dialog<'a, Message> {
    Dialog {
        base: base._boxed(),
        open,
        title: None,
        description: None,
        content: Vec::new(),
        footer: None,
        breakpoint: Breakpoint::sm(),
        on_close: None,
        close_button: true,
        width: 384.0,
        padding: 16.0,
    }
}

impl<'a, Message: Clone + 'a> Dialog<'a, Message> {
    /// Sets the title (`text-base leading-none font-medium`).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the description (`text-sm text-muted-foreground`).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Appends content below the header, `gap-4` apart.
    pub fn content(
        mut self,
        content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.content.push(content._boxed());
        self
    }

    /// Sets the footer: a muted band at the bottom of the dialog
    /// (`bg-muted/50 border-t p-4`), its content aligned to the right.
    pub fn footer(
        mut self,
        footer: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.footer = Some(footer._boxed());
        self
    }

    /// Sets the buttons of the footer, laid out like a `DialogFooter`
    /// (`flex flex-col-reverse gap-2 sm:flex-row sm:justify-end`): in a row
    /// aligned to the right from the `sm` breakpoint on, and below it
    /// stacked in reverse order, filling the footer.
    ///
    /// `buttons` is called twice, with whether the buttons fill the footer,
    /// to build them for both layouts: give them a
    /// [`Length::Fill`] width when they do.
    pub fn footer_buttons(mut self, buttons: impl Fn(bool) -> Vec<Element<'a, Message>>) -> Self {
        let row = Row::with_children(buttons(false)).spacing(8);
        let mut stack = buttons(true);
        stack.reverse();

        self.footer = Some(
            self.breakpoint
                .either(
                    row,
                    Column::with_children(stack).spacing(8).width(Length::Fill),
                )
                ._boxed(),
        );
        self
    }

    /// Sets the message produced when the user closes the dialog (close
    /// button, <kbd>Escape</kbd> or a click outside).
    pub fn on_close(mut self, message: Message) -> Self {
        self.on_close = Some(message);
        self
    }

    /// Shows or hides the close button in the top-right corner.
    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    /// Sets the maximum width from the `sm` breakpoint on. Defaults to
    /// `sm:max-w-sm` (384); below the breakpoint, the dialog fills the
    /// window but for a 16px margin (`max-w-[calc(100%-2rem)]`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets the padding. Defaults to `p-4`; command dialogs use `0.0`.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }
}

/// The header of a dialog: a title (`text-base leading-none font-medium`)
/// and a description, `gap-2` apart.
pub fn header<'a, Message: 'a>(
    title: Option<String>,
    description: Option<String>,
    centered: bool,
) -> Option<Element<'a, Message>> {
    if title.is_none() && description.is_none() {
        return None;
    }

    let mut children: Vec<Element<'a, Message>> = Vec::new();
    if let Some(title) = title {
        children.push(title_text(title).line_height(iced::Pixels(16.0))._boxed());
    }
    if let Some(description) = description {
        children.push(description_text(description, centered)._boxed());
    }

    Some(
        Column::with_children(children)
            .spacing(8)
            .align_x(if centered {
                Alignment::Center
            } else {
                Alignment::Start
            })
            .width(Length::Fill)
            ._boxed(),
    )
}

/// The title of a dialog, sheet or drawer (`text-base font-medium`).
pub fn title_text<'a>(title: String) -> text::Text<'a> {
    text(title)
        .size(style::text::BASE)
        // `cn-font-heading`
        .font(font::heading(iced::font::Weight::Medium))
        .line_height(iced::Pixels(24.0))
        .style(|theme: &Theme| text::Style {
            color: Some(tokens(theme).palette.foreground),
            selection: None,
        })
}

/// The description of an alert dialog or a drawer (`text-sm text-balance
/// text-muted-foreground`): a [`description_text`] with balanced lines.
pub fn balanced_description<'a, Message: 'a>(
    description: String,
    centered: bool,
) -> Element<'a, Message> {
    super::typography::balance(description_text(description, centered))._boxed()
}

/// The description of a dialog, sheet or drawer (`text-sm
/// text-muted-foreground`).
pub fn description_text<'a>(description: String, centered: bool) -> text::Text<'a> {
    text(description)
        .size(style::text::SM)
        .line_height(iced::Pixels(20.0))
        .align_x(if centered {
            iced::alignment::Horizontal::Center
        } else {
            iced::alignment::Horizontal::Left
        })
        .style(|theme: &Theme| text::Style {
            color: Some(tokens(theme).palette.muted_foreground),
            selection: None,
        })
}

/// The close button of dialogs and sheets: a ghost `icon-sm` button with
/// an `X`.
pub fn close_button<'a, Message: Clone + 'a>(on_close: Option<Message>) -> Element<'a, Message> {
    icon_button(lucide::X)
        .variant(Variant::Ghost)
        .size(Size::IconSm)
        .on_press_maybe(on_close)
        .into()
}

/// The backdrop of modal overlays: `bg-black/10 backdrop-blur-xs`.
///
/// iced cannot blur what is behind an overlay, so the blur is approximated
/// by washing the window out a little with the background color (a blur
/// lowers the contrast of what it covers) before dimming it.
pub fn backdrop(theme: &Theme) -> Color {
    // A `background/20` wash under `black/10`, composed as a single color.
    const WASH: f32 = 0.2;
    const DIM: f32 = 0.1;

    let background = tokens(theme).palette.background;
    let a = 1.0 - (1.0 - DIM) * (1.0 - WASH);
    let scale = (1.0 - DIM) * WASH / a;

    Color {
        r: background.r * scale,
        g: background.g * scale,
        b: background.b * scale,
        a,
    }
}

/// The style of a dialog panel (`rounded-xl bg-popover
/// text-popover-foreground ring-1 ring-foreground/10`).
pub fn panel(theme: &Theme) -> container::Style {
    let t = tokens(theme);

    container::Style {
        background: Some(Background::Color(t.palette.popover)),
        text_color: Some(t.palette.popover_foreground),
        border: style::ring_border(&t, t.radius_xl()),
        ..container::Style::default()
    }
}

/// The padding of the [`Layer`] of dialogs: the 16px margin around them
/// (`max-w-[calc(100%-2rem)]`), minus their ring, drawn outside of them.
pub const LAYER_PADDING: f32 = 15.0;

/// Wraps the content of a dialog in a [`panel`] of the given maximum width,
/// from the `sm` breakpoint on; below it, the panel fills the window but
/// for the 16px margin of its [`Layer`] (`max-w-[calc(100%-2rem)]`).
pub fn surface<'a, Message: 'a>(
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    max_width: f32,
) -> Element<'a, Message> {
    responsive_surface(content, &Breakpoint::sm(), max_width, f32::INFINITY)
}

/// Wraps the content of a dialog in a [`panel`], `wide` at most from the
/// given breakpoint on and `narrow` at most below it. The panel must be the
/// content of a [`Layer`] with a padding of [`LAYER_PADDING`], which measures the window
/// for the breakpoint.
///
/// Like CSS `ring-1`, the ring is drawn outside of the panel, over the
/// backdrop, so a [`footer_band`] reaches the edges of the panel.
pub fn responsive_surface<'a, Message: 'a>(
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    breakpoint: &Breakpoint,
    wide: f32,
    narrow: f32,
) -> Element<'a, Message> {
    let panel = container(content)
        .width(Length::Fill)
        .style(|theme: &Theme| container::Style {
            border: style::rounded(tokens(theme).radius_xl()),
            ..panel(theme)
        });

    let ring = container(panel)
        .padding(1)
        .width(Length::Fill)
        .style(|theme: &Theme| {
            let t = tokens(theme);

            container::Style {
                border: style::ring_border(&t, t.radius_xl() + 1.0),
                ..container::Style::default()
            }
        });

    // The ring adds a pixel on each side.
    breakpoint
        .measure(ring, 2.0 * LAYER_PADDING)
        .max_width(wide + 2.0, narrow + 2.0)
        ._boxed()
}

/// The footer band of dialogs and alert dialogs: `bg-muted/50 border-t
/// p-4 rounded-b-xl`.
pub fn footer_band<'a, Message: 'a>(
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
) -> Element<'a, Message> {
    let rule =
        container(space().width(Length::Fill).height(1)).style(|theme: &Theme| container::Style {
            background: Some(Background::Color(tokens(theme).palette.border)),
            ..container::Style::default()
        });

    container(Column::with_children([
        rule._boxed(),
        container(content).padding(16).width(Length::Fill)._boxed(),
    ]))
    .width(Length::Fill)
    .style(|theme: &Theme| {
        let t = tokens(theme);
        let radius = t.radius_xl();

        container::Style {
            background: Some(Background::Color(alpha(t.palette.muted, 0.5))),
            border: Border {
                radius: border::radius(0).bottom_left(radius).bottom_right(radius),
                ..Border::default()
            },
            ..container::Style::default()
        }
    })
    ._boxed()
}

impl<'a, Message: Clone + 'a> From<Dialog<'a, Message>> for Element<'a, Message> {
    fn from(dialog: Dialog<'a, Message>) -> Self {
        let footer = dialog.footer.map(|footer| {
            // `sm:justify-end`, unless the footer fills the band.
            footer_band(container(footer).align_right(Length::Fill))
        });

        let mut body_children: Vec<Element<'a, Message>> = Vec::new();
        if let Some(header) = header(dialog.title, dialog.description, false) {
            body_children.push(header);
        }
        body_children.extend(dialog.content);
        let body = Column::with_children(body_children)
            .spacing(16)
            .width(Length::Fill);

        let mut inner_children: Vec<Element<'a, Message>> = vec![
            container(body)
                .padding(dialog.padding)
                .width(Length::Fill)
                ._boxed(),
        ];
        if let Some(footer) = footer {
            inner_children.push(footer);
        }
        let inner = Column::with_children(inner_children).width(Length::Fill);

        let mut layer_children: Vec<Element<'a, Message>> = vec![inner._boxed()];

        if dialog.close_button {
            // `absolute top-2 right-2`
            layer_children.push(
                container(close_button(dialog.on_close.clone()))
                    .padding(8)
                    .align_right(Length::Fill)
                    ._boxed(),
            );
        }

        let layers = Stack::with_children(layer_children);

        let panel = responsive_surface(layers, &dialog.breakpoint, dialog.width, f32::INFINITY);

        Layer::new(dialog.base, panel, dialog.open)
            .padding(Padding::new(LAYER_PADDING))
            .backdrop_with(backdrop)
            .on_dismiss_maybe(dialog.on_close)
            ._boxed()
    }
}
