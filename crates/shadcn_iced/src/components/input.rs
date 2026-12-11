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

use iced::widget::text_input::{self, Status, Style};
use iced::widget::{Id, TextInput};
use iced::{Background, Border, Color, Length, Pixels, Theme, border};

/// A text input. See the [module documentation](self).
pub struct Input<'a, Message: Clone> {
    raw: TextInput<'a, Message>,
    invalid: bool,
    icon: Option<Icon>,
    chromeless: bool,
    /// Whether the font size was set, rather than following the window.
    fixed_size: bool,
    /// Whether [`Input::on_input`] was set: the input is disabled without.
    enabled: bool,
    /// The message of <kbd>Enter</kbd>, which a disabled input does not
    /// produce (an iced text input does, once clicked).
    on_submit: Option<Message>,
}

/// Creates an [`Input`] with a placeholder and a value.
///
/// The input is disabled until [`Input::on_input`] is set.
pub fn input<'a, Message: Clone + 'a>(placeholder: &str, value: &str) -> Input<'a, Message> {
    Input {
        raw: TextInput::new(placeholder, value)
            .size(style::text::SM)
            .line_height(Pixels(20.0))
            // `h-8 px-2.5 py-1 md:text-sm`, plus the 1px border.
            .padding([6, 11])
            .font(font::sans()),
        invalid: false,
        icon: None,
        chromeless: false,
        fixed_size: false,
        enabled: false,
        on_submit: None,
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

    /// Sets the message produced when <kbd>Enter</kbd> is pressed, while
    /// the input is enabled.
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }

    /// Sets the message produced when text is pasted.
    pub fn on_paste(mut self, f: impl Fn(String) -> Message + 'a) -> Self {
        self.raw = self.raw.on_paste(f);
        self
    }

    /// Hides the value, for passwords.
    pub fn secure(mut self, secure: bool) -> Self {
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
    pub fn padding(mut self, padding: impl Into<iced::Padding>) -> Self {
        self.raw = self.raw.padding(padding);
        self
    }

    /// Adds a leading icon.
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
    /// one, for example) are left to the IME (see [`composition`](mod@composition)),
    /// and <kbd>Tab</kbd> selects the text of the input it focuses, like
    /// browsers do.
    pub fn into_adaptive(self) -> Element<'a, Message> {
        if self.fixed_size {
            return composition(self.into_text_input())
                .select_on_tab(true)
                .into();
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
        .select_on_tab(true)
        .into()
    }

    /// Returns the underlying iced [`TextInput`], styled, with the font
    /// size of wide windows (`md:text-sm`) unless set. Prefer
    /// [`Input::into_adaptive`], which follows the window.
    pub fn into_text_input(self) -> TextInput<'a, Message> {
        let invalid = self.invalid;
        let chromeless = self.chromeless;
        let mut raw = self.raw;

        if let Some(message) = self.on_submit.filter(|_| self.enabled) {
            raw = raw.on_submit(message);
        }

        if let Some(icon) = self.icon {
            // The padding stays the one of the input (`px-2.5`), or the
            // one set: the icon has its own spacing.
            raw = raw.icon(text_input::Icon {
                font: font::ICONS,
                code_point: icon.codepoint(),
                size: Some(Pixels(16.0)),
                spacing: 8.0,
                side: text_input::Side::Left,
            });
        }

        raw.style(move |theme, status| {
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
        let disabled = !input.enabled;

        // A disabled input lets go of the focus, and is out of the focus
        // order (the focus of iced's text input outlives its `on_input`).
        if input.chromeless {
            return FocusWithin::new(input.into_adaptive(), |_, _| focus::Style::default())
                .disabled(disabled)
                .into();
        }

        FocusWithin::new(input.into_adaptive(), move |theme, status| {
            ring(theme, status, invalid)
        })
        .disabled(disabled)
        .into()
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
        icon: alpha(p.muted_foreground, opacity),
        placeholder: alpha(p.muted_foreground, opacity),
        value: alpha(p.foreground, opacity),
        selection: alpha(p.primary, if dark { 0.4 } else { 0.2 }),
    }
}
