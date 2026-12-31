//! Displays a form input field.
//!
//! Port of <https://ui.shadcn.com/docs/components/input>.
//!
//! ```no_run
//! # use shadcn_iced::input::input;
//! # #[derive(Clone)] enum Message { Email(String) }
//! # fn view(email: &str) -> iced::Element<'_, Message> {
//! input("Email", email).on_input(Message::Email).into()
//! # }
//! ```
use shadcn_iced_core::icon::Icon;
use shadcn_iced_core::primitive::breakpoint::{self, adaptive};
use shadcn_iced_core::primitive::focus;
use shadcn_iced_core::primitive::{FocusWithin, composition};
use shadcn_iced_core::theme::{alpha, tokens};
use shadcn_iced_core::{Element, font, style};

use iced::advanced::Widget as _;
use iced::widget::text_input::{Status, Style};
use iced::widget::{Id, Stack, TextInput, container, text};
use iced::{Background, Border, Color, Length, Padding, Pixels, Theme, border};

/// The size of the icon of an input (`size-4`).
const ICON_SIZE: f32 = 16.0;

/// The space between the icon and the text of an input (`gap-2`).
const ICON_SPACING: f32 = 8.0;

/// A text input. See the [module documentation](self).
pub struct Input<'a, Message: Clone> {
    raw: TextInput<'a, Message>,
    invalid: bool,
    icon: Option<Icon>,
    padding: Padding,
    /// Whether it takes text, which decides the opacity of its icon.
    enabled: bool,
    chromeless: bool,
    /// Whether the font size was set, rather than following the window.
    fixed_size: bool,
    secure: bool,
}

/// Creates an [`Input`] with a placeholder and a value.
///
/// The input is disabled until [`Input::on_input`] is set.
pub fn input<'a, Message: Clone + 'a>(
    placeholder: impl text::IntoFragment<'a>,
    value: impl text::IntoFragment<'a>,
) -> Input<'a, Message> {
    // `h-8 px-2.5 py-1 md:text-sm`, plus the 1px border.
    let padding = Padding::from([6, 11]);

    Input {
        raw: TextInput::new(placeholder, value)
            .size(style::text::SM)
            .line_height(Pixels(20.0))
            .padding(padding)
            .font(font::sans()),
        invalid: false,
        icon: None,
        padding,
        enabled: false,
        chromeless: false,
        fixed_size: false,
        secure: false,
    }
}

impl<'a, Message: Clone + 'a> Input<'a, Message> {
    /// Sets the message produced when the value changes.
    pub fn on_input(mut self, f: impl Fn(String) -> Message + 'a) -> Self {
        self.raw = self.raw.on_input(f);
        self.enabled = true;
        self
    }

    /// Sets the message produced when the value changes, if any.
    pub fn on_input_maybe(mut self, f: Option<impl Fn(String) -> Message + 'a>) -> Self {
        self.enabled = f.is_some();
        self.raw = self.raw.on_input_maybe(f);
        self
    }

    /// Sets the message produced when <kbd>Enter</kbd> is pressed.
    pub fn on_submit(mut self, message: Message) -> Self {
        self.raw = self.raw.on_submit(message);
        self
    }

    /// Sets the message produced when text is pasted.
    pub fn on_paste(mut self, f: impl Fn(String) -> Message + 'a) -> Self {
        self.raw = self.raw.on_paste(f);
        self
    }

    /// Hides the value, for passwords.
    pub fn secure(mut self, secure: bool) -> Self {
        self.secure = secure;
        self.raw = self.raw.secure(secure);
        self
    }

    /// Marks the input as invalid (`aria-invalid`).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Removes the border, background and focus ring, e.g. to embed the
    /// input in an [`input_group`](super::input_group).
    pub fn chromeless(mut self, chromeless: bool) -> Self {
        self.chromeless = chromeless;
        self
    }

    /// Sets the font size. By default, inputs are `text-base md:text-sm`:
    /// they use `text-base` (16px) in windows narrower than the `md`
    /// breakpoint (768px), and `text-sm` (14px) from it on (see
    /// [`adaptive`]).
    ///
    /// The line height stays at 20px, which keeps the `h-8` height.
    pub fn text_size(mut self, size: impl Into<Pixels>) -> Self {
        self.raw = self.raw.size(size);
        self.fixed_size = true;
        self
    }

    /// Sets the padding.
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self.raw = self.raw.padding(self.padding);
        self
    }

    /// Adds a leading icon, drawn inside the padding, before the text.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the [`Id`] of the input, to focus it with an operation.
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.raw = self.raw.id(id);
        self
    }

    /// Sets the width. Inputs fill the available width by default.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.raw = self.raw.width(width);
        self
    }

    /// Returns the underlying iced [`TextInput`], styled, adapted to the
    /// width of the window (`text-base md:text-sm`) unless its font size
    /// was set.
    ///
    /// The keys pressed while a text is composed with an IME (the Japanese
    /// one, for example) are left to the IME (see [`composition`]).
    pub fn into_adaptive(mut self) -> Element<'a, Message> {
        let padding = self.padding;
        let opacity = if self.enabled {
            1.0
        } else {
            style::DISABLED_OPACITY
        };

        let icon = self.icon.take().map(|icon| {
            container(
                icon.sized(ICON_SIZE)
                    .style(move |theme: &Theme| text::Style {
                        color: Some(alpha(tokens(theme).palette.muted_foreground, opacity)),
                        selection: None,
                    }),
            )
            .padding(padding)
            .center_y(Length::Fill)
            ._boxed()
        });

        // The text input of iced has no icon: it leaves room for this one,
        // drawn over it, which lets the pointer through.
        if icon.is_some() {
            self = self.padding(padding.left(padding.left + ICON_SIZE + ICON_SPACING));
        }

        let field = self.into_field();
        // A stack does not fill the available width as its content does.
        let width = field.size().width;

        // A stack without an icon too: the input keeps its state (its focus,
        // its caret...) when the icon comes and goes.
        Stack::with_children([field].into_iter().chain(icon))
            .width(width)
            ._boxed()
    }

    /// The text input of [`Input::into_adaptive`], without the icon.
    fn into_field(self) -> Element<'a, Message> {
        let secure = self.secure;
        if self.fixed_size {
            return composition(self.into_text_input()).secure(secure).into();
        }

        composition(adaptive(
            self.into_text_input(),
            breakpoint::MD,
            |input, wide| {
                input.size(if wide {
                    style::text::SM
                } else {
                    style::text::BASE
                })
            },
        ))
        .secure(secure)
        ._boxed()
    }

    /// Returns the underlying iced [`TextInput`], styled, with the font
    /// size of wide windows (`md:text-sm`) unless set. Prefer
    /// [`Input::into_adaptive`], which follows the window.
    ///
    /// A text input of iced has no icon: that of [`Input::icon`] is left out.
    pub fn into_text_input(self) -> TextInput<'a, Message> {
        let invalid = self.invalid;
        let chromeless = self.chromeless;

        self.raw.style(move |theme, status| {
            let mut style = style(theme, status, invalid);

            if chromeless {
                style.background = Background::Color(Color::TRANSPARENT);
                style.border = Border::default();
            }

            style
        })
    }
}

impl<'a, Message: Clone + 'a> From<Input<'a, Message>> for Element<'a, Message> {
    fn from(input: Input<'a, Message>) -> Self {
        let invalid = input.invalid;

        if input.chromeless {
            return input.into_adaptive();
        }

        FocusWithin::new(input.into_adaptive(), move |theme, status| {
            ring(theme, status, invalid)
        })
        ._boxed()
    }
}

/// The ring drawn around a focused or invalid control
/// (`focus-visible:ring-3 ring-ring/50`, `aria-invalid:ring-3
/// ring-destructive/20`).
pub fn ring(theme: &Theme, status: focus::Status, invalid: bool) -> focus::Style {
    let t = tokens(theme);

    focus::Style {
        ring: match (status.focused, invalid) {
            (_, true) => Some(style::invalid_outset_ring(&t, t.radius_lg())),
            (true, false) => Some(style::ring(&t, t.radius_lg())),
            (false, false) => None,
        },
        ..focus::Style::default()
    }
}

/// The style of an input (`rounded-lg border border-input bg-transparent
/// dark:bg-input/30`).
pub fn style(theme: &Theme, status: Status, invalid: bool) -> Style {
    let t = tokens(theme);
    let p = &t.palette;
    let dark = t.is_dark();

    let focused = matches!(status, Status::Focused { .. });
    let disabled = status == Status::Disabled;

    let border_color = if invalid {
        // `aria-invalid:border-destructive dark:aria-invalid:border-destructive/50`
        alpha(p.destructive, if dark { 0.5 } else { 1.0 })
    } else if focused {
        p.ring
    } else {
        p.input
    };

    // `disabled:opacity-50 disabled:bg-input/50 dark:disabled:bg-input/80`
    let opacity = if disabled {
        style::DISABLED_OPACITY
    } else {
        1.0
    };

    let background = match (dark, disabled) {
        (false, false) => Color::TRANSPARENT,
        (true, false) => alpha(p.input, 0.3),
        (false, true) => alpha(p.input, 0.5 * opacity),
        (true, true) => alpha(p.input, 0.8 * opacity),
    };

    Style {
        background: Background::Color(background),
        border: Border {
            color: alpha(border_color, opacity),
            width: 1.0,
            radius: border::radius(t.radius_lg()),
        },
        placeholder: alpha(p.muted_foreground, opacity),
        value: alpha(p.foreground, opacity),
        selection: alpha(p.primary, if dark { 0.4 } else { 0.2 }),
    }
}
