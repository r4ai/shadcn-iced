//! Displays a form textarea.
//!
//! Port of <https://ui.shadcn.com/docs/components/textarea>.
//!
//! The text lives in a [`Content`] stored in your state:
//!
//! ```no_run
//! # use shadcn_iced::textarea::{textarea, Content, Action};
//! # #[derive(Clone)] enum Message { Edit(Action) }
//! # fn view(content: &Content) -> iced::Element<'_, Message> {
//! textarea(content).placeholder("Type your message here.").on_action(Message::Edit).into()
//! # }
//! ```
use shadcn_iced_core::primitive::breakpoint::{self, adaptive};
use shadcn_iced_core::{Element, font, style};

use iced::widget::text_editor::{self, Status, Style};
use iced::widget::{TextEditor, text_input};
use iced::{Length, Pixels, Theme};

pub use text_editor::{Action, Content};

/// A multi-line text input. See the [module documentation](self).
pub struct Textarea<'a, Message> {
    raw: TextEditor<'a, iced::advanced::text::highlighter::PlainText, Message>,
    invalid: bool,
    disabled: bool,
    /// Whether the font size was set, rather than following the window.
    fixed_size: bool,
}

/// Creates a [`Textarea`] editing the given [`Content`].
pub fn textarea<'a, Message: Clone + 'a>(content: &'a Content) -> Textarea<'a, Message> {
    Textarea {
        raw: TextEditor::new(content)
            .size(style::text::SM)
            .line_height(Pixels(20.0))
            // `min-h-16 px-2.5 py-2 md:text-sm`, plus the 1px border.
            .padding([9, 11])
            .font(font::sans())
            // iced applies the minimum height inside the padding.
            .min_height(64 - 18)
            .key_binding(move |press| {
                word_deletion(&press, content.selection().is_some())
                    .or_else(|| text_editor::Binding::from_key_press(press))
            }),
        invalid: false,
        disabled: true,
        fixed_size: false,
    }
}

impl<'a, Message: Clone + 'a> Textarea<'a, Message> {
    /// Sets the placeholder.
    pub fn placeholder(mut self, placeholder: impl iced::widget::text::IntoFragment<'a>) -> Self {
        self.raw = self.raw.placeholder(placeholder);
        self
    }

    /// Sets the message produced on every edit. Without it, the textarea is
    /// disabled.
    pub fn on_action(mut self, f: impl Fn(Action) -> Message + 'a) -> Self {
        self.raw = self.raw.on_action(f);
        self.disabled = false;
        self
    }

    /// Sets the font size, with its Tailwind line height. By default,
    /// textareas are `text-base md:text-sm`: they use `text-base` (16px) in
    /// windows narrower than the `md` breakpoint (768px), and `text-sm`
    /// (14px) from it on (see [`adaptive`]).
    pub fn text_size(mut self, size: f32) -> Self {
        self.raw = self.raw.size(size).line_height(style::text::leading(size));
        self.fixed_size = true;
        self
    }

    /// Marks the textarea as invalid.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets the height.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.raw = self.raw.height(height);
        self
    }

    /// Sets the width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.raw = self.raw.width(width);
        self
    }
}

/// <kbd>Control</kbd>+<kbd>Backspace</kbd> and
/// <kbd>Control</kbd>+<kbd>Delete</kbd> (<kbd>Alt</kbd> on macOS) delete the
/// word before or after the cursor, like a `<textarea>` and iced's text
/// inputs; with a selection, they delete it, like the plain keys.
fn word_deletion<Message>(
    press: &text_editor::KeyPress,
    selection: bool,
) -> Option<text_editor::Binding<Message>> {
    use iced::keyboard::{Key, key::Named};
    use text_editor::{Binding, Motion};

    if !matches!(press.status, Status::Focused { .. })
        || !press.modifiers.jump()
        || press.modifiers.shift()
        || selection
    {
        return None;
    }

    match press.key.as_ref() {
        Key::Named(Named::Backspace) => Some(Binding::Sequence(vec![
            Binding::Select(Motion::WordLeft),
            Binding::Backspace,
        ])),
        Key::Named(Named::Delete) => Some(Binding::Sequence(vec![
            Binding::Select(Motion::WordRight),
            Binding::Delete,
        ])),
        _ => None,
    }
}

impl<'a, Message: Clone + 'a> From<Textarea<'a, Message>> for Element<'a, Message> {
    fn from(textarea: Textarea<'a, Message>) -> Self {
        let invalid = textarea.invalid;
        let disabled = textarea.disabled;

        let raw = textarea.raw.style(move |theme, status| {
            // iced only reports the disabled status after a redraw.
            let status = if disabled { Status::Disabled } else { status };

            style(theme, status, invalid)
        });

        let raw: Element<'a, Message> = if textarea.fixed_size {
            raw.into()
        } else {
            adaptive(raw, breakpoint::MD, |raw, wide| {
                let size = if wide {
                    style::text::SM
                } else {
                    style::text::BASE
                };

                raw.size(size).line_height(style::text::leading(size))
            })
            .into()
        };

        // The keys of a text composed with an IME are left to the IME.
        let raw = shadcn_iced_core::primitive::composition(raw);

        shadcn_iced_core::primitive::FocusWithin::new(raw, move |theme, status| {
            super::input::ring(theme, status, invalid)
        })
        .disabled(disabled)
        .into()
    }
}

/// The style of a textarea: the same as an
/// [input's](super::input::style).
pub fn style(theme: &Theme, status: Status, invalid: bool) -> Style {
    let input = super::input::style(
        theme,
        match status {
            Status::Active => text_input::Status::Active,
            Status::Hovered => text_input::Status::Hovered,
            Status::Focused { is_hovered } => text_input::Status::Focused { is_hovered },
            Status::Disabled => text_input::Status::Disabled,
        },
        invalid,
    );

    Style {
        background: input.background,
        border: input.border,
        placeholder: input.placeholder,
        value: input.value,
        selection: input.selection,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::{Key, Modifiers, key};
    use text_editor::{Binding, KeyPress, Motion};

    fn press(named: key::Named, modifiers: Modifiers) -> KeyPress {
        KeyPress {
            key: Key::Named(named),
            modified_key: Key::Named(named),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            modifiers,
            text: None,
            status: Status::Focused { is_hovered: false },
        }
    }

    #[test]
    fn control_backspace_and_delete_delete_a_word() {
        let jump = if cfg!(target_os = "macos") {
            Modifiers::ALT
        } else {
            Modifiers::CTRL
        };

        assert!(matches!(
            word_deletion::<()>(&press(key::Named::Backspace, jump), false).as_ref(),
            Some(Binding::Sequence(keys))
                if matches!(keys.as_slice(), [Binding::Select(Motion::WordLeft), Binding::Backspace])
        ));
        assert!(matches!(
            word_deletion::<()>(&press(key::Named::Delete, jump), false).as_ref(),
            Some(Binding::Sequence(keys))
                if matches!(keys.as_slice(), [Binding::Select(Motion::WordRight), Binding::Delete])
        ));

        // The plain keys, a selection and Shift keep iced's bindings.
        assert!(
            word_deletion::<()>(&press(key::Named::Backspace, Modifiers::empty()), false).is_none()
        );
        assert!(word_deletion::<()>(&press(key::Named::Backspace, jump), true).is_none());
        assert!(
            word_deletion::<()>(
                &press(key::Named::Backspace, jump | Modifiers::SHIFT),
                false
            )
            .is_none()
        );
        assert!(word_deletion::<()>(&press(key::Named::Enter, jump), false).is_none());

        let mut unfocused = press(key::Named::Backspace, jump);
        unfocused.status = Status::Active;
        assert!(word_deletion::<()>(&unfocused, false).is_none());
    }
}
