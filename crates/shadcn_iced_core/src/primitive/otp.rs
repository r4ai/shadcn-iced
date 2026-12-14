//! The input behind one-time password slots, like
//! [input-otp](https://input-otp.rodz.dev).
//!
//! A one-time password is typed into a single invisible text input, which
//! keeps the editing, the selection and pasting of a text input, while the
//! slots show its characters. [`Otp`] is that input: it keeps the value to
//! its length without whitespace, tracks the focus, tells which slot is
//! active (the one the next character goes to) and blinks the caret. The
//! slots are drawn by you, from a [`Status`].
//!
//! A code can be typed with an input method editor (IME) on, like a
//! Japanese one: the text being composed is shown over the active slot,
//! where the IME is asked for, and the full-width characters committed
//! (`１２３`) are taken as their ASCII forms (`123`).
//!
//! ```no_run
//! # use shadcn_iced_core::primitive::otp::{Otp, Status};
//! # use iced::{Point, Rectangle, Size};
//! # #[derive(Clone)] enum Message { Code(String) }
//! # fn view(code: &str) -> iced::Element<'_, Message> {
//! let slots: Vec<Rectangle> = (0..6)
//!     .map(|i| Rectangle::new(Point::new(i as f32 * 32.0, 0.0), Size::new(32.0, 32.0)))
//!     .collect();
//!
//! Otp::new(6, code, Message::Code)
//!     .slots(slots, Size::new(192.0, 32.0))
//!     .draw(|renderer, theme, bounds, status: Status| {
//!         // Draw the slots in `bounds`, the characters of `status.value`,
//!         // a ring around `status.active` and the caret if `status.caret`.
//!     })
//!     .into()
//! # }
//! ```
use std::rc::Rc;

use iced::advanced::InputMethod;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Id, Operation, Tree, Widget, operation, tree};
use iced::advanced::{Clipboard, Shell};
use iced::time::{Duration, Instant};
use iced::widget::text_input::{self, TextInput};
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Renderer, Size,
    Theme, mouse, window,
};

/// How long the caret stays visible, then hidden.
const BLINK: Duration = Duration::from_millis(500);

/// What the slots of an [`Otp`] show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status<'a> {
    /// The characters of the value, one per slot.
    pub value: &'a [char],
    /// Whether the input is focused.
    pub focused: bool,
    /// The slot the next character goes to (the last one when they are all
    /// filled), while focused.
    pub active: Option<usize>,
    /// Whether the caret blinks on in the active slot. Draw it only when
    /// that slot is empty (it is the last, filled one once all are).
    pub caret: bool,
}

/// The input of one-time password slots. See the [module
/// documentation](self).
pub struct Otp<'a, Message> {
    input: TextInput<'a, Message>,
    on_input: Rc<dyn Fn(String) -> Message + 'a>,
    disabled: bool,
    value: Vec<char>,
    length: usize,
    slots: Vec<Rectangle>,
    size: Size,
    text_size: Pixels,
    #[allow(clippy::type_complexity)]
    draw: Option<Box<dyn Fn(&mut Renderer, &Theme, Rectangle, Status<'_>) + 'a>>,
}

impl<'a, Message: Clone + 'a> Otp<'a, Message> {
    /// Creates an input of `length` characters showing `value`. The
    /// whitespace is removed from what is typed or pasted, and the extra
    /// characters are dropped.
    pub fn new(length: usize, value: &str, on_input: impl Fn(String) -> Message + 'a) -> Self {
        // A value set by the application is kept like a typed one.
        let value = normalize(value, length);
        let on_input: Rc<dyn Fn(String) -> Message + 'a> =
            Rc::new(move |value| on_input(normalize(&value, length)));

        Self {
            input: TextInput::new("", &value)
                .on_input({
                    let on_input = on_input.clone();
                    move |value| on_input(value)
                })
                .size(1)
                .padding(0)
                .style(|_, _| text_input::Style {
                    background: Background::Color(Color::TRANSPARENT),
                    border: Border::default(),
                    icon: Color::TRANSPARENT,
                    placeholder: Color::TRANSPARENT,
                    value: Color::TRANSPARENT,
                    selection: Color::TRANSPARENT,
                }),
            on_input,
            disabled: false,
            value: value.chars().collect(),
            length,
            slots: Vec::new(),
            size: Size::ZERO,
            text_size: Pixels(16.0),
            draw: None,
        }
    }

    /// Sets where the slots are, relative to the input, and the size of the
    /// input. The characters are reported as texts of the slots to
    /// operations.
    pub fn slots(mut self, slots: Vec<Rectangle>, size: Size) -> Self {
        self.slots = slots;
        self.size = size;
        self
    }

    /// Sets the size of the text the slots show, for the text composed with
    /// an IME. 16px by default.
    pub fn text_size(mut self, size: impl Into<Pixels>) -> Self {
        self.text_size = size.into();
        self
    }

    /// Draws the slots in the bounds of the input.
    pub fn draw(
        mut self,
        draw: impl Fn(&mut Renderer, &Theme, Rectangle, Status<'_>) + 'a,
    ) -> Self {
        self.draw = Some(Box::new(draw));
        self
    }

    /// Sets the message produced when <kbd>Enter</kbd> is pressed.
    pub fn on_submit(mut self, message: Message) -> Self {
        self.input = self.input.on_submit(message);
        self
    }

    /// Disables the input: it cannot be focused, typed into or submitted
    /// anymore, and loses the focus if it had it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.input = if disabled {
            self.input.on_input_maybe(None::<fn(String) -> Message>)
        } else {
            let on_input = self.on_input.clone();
            self.input.on_input(move |value| on_input(value))
        };

        self
    }

    /// Sets the [`Id`] of the text input.
    pub fn id(mut self, id: impl Into<iced::widget::Id>) -> Self {
        self.input = self.input.id(id);
        self
    }
}

#[derive(Debug)]
struct State {
    focused: bool,
    since: Instant,
    /// The slot the caret blinks in since `since`: input-otp mounts the
    /// caret anew in the slot that becomes active, so that its blink
    /// starts over, visible.
    blink_slot: Option<usize>,
    /// The selection of the text input once [`select_slot`] went over it.
    selection: Option<(usize, usize)>,
}

/// The paragraph of the text input.
type Paragraph = <Renderer as iced::advanced::text::Renderer>::Paragraph;

struct FocusQuery(bool);

impl Operation for FocusQuery {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<()>)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        state: &mut dyn operation::Focusable,
    ) {
        self.0 |= state.is_focused();
    }
}

/// Takes the focus away from the text input.
struct Unfocus;

impl Operation for Unfocus {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<()>)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        state: &mut dyn operation::Focusable,
    ) {
        state.unfocus();
    }
}

impl<Message> Otp<'_, Message> {
    /// The selection of the text input as input-otp makes it, and whether
    /// it differs from the one of the text input.
    fn selection(&self, tree: &Tree) -> ((usize, usize), bool) {
        let input = tree.children[0]
            .state
            .downcast_ref::<text_input::State<Paragraph>>();
        let value: String = self.value.iter().collect();
        let current = match input.cursor().state(&text_input::Value::new(&value)) {
            text_input::cursor::State::Index(index) => (index, index),
            text_input::cursor::State::Selection { start, end } => (start, end),
        };
        let previous = tree.state.downcast_ref::<State>().selection;

        let selection = select_slot(current, self.value.len(), self.length, previous);

        (selection, selection != current)
    }

    /// The slot the next character goes to, while focused.
    fn active_slot(&self, tree: &Tree, focused: bool) -> Option<usize> {
        if !focused || self.length == 0 {
            return None;
        }

        let ((start, end), _) = self.selection(tree);

        Some(start.min(end).min(self.length - 1))
    }
}

impl<'a, Message: Clone + 'a> Widget<Message, Theme, Renderer> for Otp<'a, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focused: false,
            since: Instant::now(),
            blink_slot: None,
            selection: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(
            &self.input as &dyn Widget<Message, Theme, Renderer>,
        )]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.input as &dyn Widget<Message, Theme, Renderer>]);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let input = Widget::<Message, Theme, Renderer>::layout(
            &mut self.input,
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(self.size, self.size),
        );

        layout::Node::with_children(self.size, vec![input])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        // A disabled input is out of the focus order.
        if !self.disabled {
            Widget::<Message, Theme, Renderer>::operate(
                &mut self.input,
                &mut tree.children[0],
                layout.children().next().unwrap(),
                renderer,
                operation,
            );
        }

        // The characters of the slots are texts of their own.
        let offset = layout.bounds().position() - Point::ORIGIN;
        let mut buffer = [0; 4];

        for (slot, c) in self.slots.iter().zip(&self.value) {
            operation.text(None, *slot + offset, c.encode_utf8(&mut buffer));
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let input_layout = layout.children().next().unwrap();
        let had_input_method = shell.input_method().is_enabled();

        // Disabled while focused, the input lets go of the focus, like a
        // disabled `<input>`: it neither shows it nor submits with Enter.
        if self.disabled {
            let mut query = FocusQuery(false);
            Widget::<Message, Theme, Renderer>::operate(
                &mut self.input,
                &mut tree.children[0],
                input_layout,
                renderer,
                &mut query,
            );

            if query.0 {
                Widget::<Message, Theme, Renderer>::operate(
                    &mut self.input,
                    &mut tree.children[0],
                    input_layout,
                    renderer,
                    &mut Unfocus,
                );
            }

            let state = tree.state.downcast_mut::<State>();

            if query.0 || state.focused {
                state.focused = false;
                shell.request_redraw();
            }

            return;
        }

        // The caret moved by the last event (with the value it changed, now
        // shown) selects a slot, so that the next character replaces it.
        if tree.state.downcast_ref::<State>().focused {
            let (selection, changed) = self.selection(tree);
            let input = tree.children[0]
                .state
                .downcast_mut::<text_input::State<Paragraph>>();

            if changed {
                input.select_range(selection.0, selection.1);
            }

            tree.state.downcast_mut::<State>().selection = Some(selection);
        }

        Widget::<Message, Theme, Renderer>::update(
            &mut self.input,
            &mut tree.children[0],
            event,
            input_layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        let mut query = FocusQuery(false);
        Widget::<Message, Theme, Renderer>::operate(
            &mut self.input,
            &mut tree.children[0],
            input_layout,
            renderer,
            &mut query,
        );

        let state = tree.state.downcast_mut::<State>();

        if state.focused != query.0 {
            state.focused = query.0;
            state.since = Instant::now();
            shell.request_redraw();
        }

        let active = self.active_slot(tree, query.0 && !self.disabled);
        let state = tree.state.downcast_mut::<State>();

        if state.blink_slot != active {
            state.blink_slot = active;
            state.since = Instant::now();
            shell.request_redraw();
        }

        if state.focused
            && let Event::Window(window::Event::RedrawRequested(now)) = event
        {
            shell.request_redraw_at(*now + BLINK);

            // The input is invisible and its text tiny: the IME is asked for
            // at the active slot, and its text shown at the size of the
            // slots.
            if !had_input_method
                && let InputMethod::Enabled {
                    cursor, preedit, ..
                } = shell.input_method_mut()
            {
                let active = self.active_slot(tree, true);

                if let Some(slot) = active.and_then(|active| self.slots.get(active)) {
                    *cursor = *slot + (layout.bounds().position() - Point::ORIGIN);
                }

                if let Some(preedit) = preedit {
                    preedit.text_size = Some(self.text_size);
                }
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let Some(draw) = &self.draw else {
            return;
        };

        let state = tree.state.downcast_ref::<State>();
        let focused = state.focused && !self.disabled;
        let active = self.active_slot(tree, focused);
        let caret = active.is_some()
            && (state.since.elapsed().as_millis() / BLINK.as_millis()).is_multiple_of(2);

        draw(
            renderer,
            theme,
            layout.bounds(),
            Status {
                value: &self.value,
                focused,
                active,
                caret,
            },
        );
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::None
        }
    }
}

impl<'a, Message: Clone + 'a> From<Otp<'a, Message>> for Element<'a, Message> {
    fn from(otp: Otp<'a, Message>) -> Self {
        // The keys of a text composed with an IME are left to the IME.
        super::composition(Element::new(otp)).into()
    }
}

/// A one-time password as its slots show it: without whitespace, with the
/// full-width characters as their ASCII forms, and `length` characters at
/// most.
pub fn normalize(value: &str, length: usize) -> String {
    value
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(half_width)
        .take(length)
        .collect()
}

/// The ASCII form of a full-width character (`１` is `1`, `Ａ` is `A`), as
/// typed with a Japanese IME on.
fn half_width(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        _ => c,
    }
}

/// The selection input-otp makes of the caret (`selectionchange`): a caret
/// within the value selects a slot, the one after it, or the one before it
/// when it moved back from a selected slot. A caret at the end of a value
/// that is not full stays there, to insert.
fn select_slot(
    (start, end): (usize, usize),
    filled: usize,
    length: usize,
    previous: Option<(usize, usize)>,
) -> (usize, usize) {
    let inserting = start == filled && filled < length;

    if filled == 0 || start != end || inserting {
        return (start, end);
    }

    let caret = start;

    if caret == 0 {
        (0, 1)
    } else if caret >= length {
        (length - 1, length)
    } else if length > 1 && filled > 1 {
        let offset = match previous {
            // Moved back from a selected slot.
            Some((from, to)) if caret < to && !(from == to && from < length) => 1,
            _ => 0,
        };

        (caret - offset, caret - offset + 1)
    } else {
        (start, end)
    }
}

#[cfg(test)]
mod tests {
    use super::{half_width, normalize, select_slot};

    #[test]
    fn values_are_normalized() {
        assert_eq!(normalize("12 3\t４５６7", 6), "123456");
        assert_eq!(normalize("１２３", 2), "12");
        assert_eq!(normalize("", 6), "");
        assert_eq!(normalize("123", 0), "");
    }

    #[test]
    fn full_width_characters_are_ascii() {
        let code: String = "１２３ａＢ９".chars().map(half_width).collect();

        assert_eq!(code, "123aB9");
        assert_eq!(half_width('あ'), 'あ');
    }

    #[test]
    fn a_caret_within_the_value_selects_a_slot() {
        // At the end of a value that is not full: inserting.
        assert_eq!(select_slot((2, 2), 2, 6, None), (2, 2));
        // Moved back from inserting: the slot after the caret.
        assert_eq!(select_slot((1, 1), 2, 6, Some((2, 2))), (1, 2));
        // Moved back again from that selected slot: the one before.
        assert_eq!(select_slot((1, 1), 2, 6, Some((1, 2))), (0, 1));
        // Forward, after a replaced slot: the next one.
        assert_eq!(select_slot((1, 1), 2, 6, Some((0, 1))), (1, 2));
        assert_eq!(select_slot((0, 0), 3, 6, Some((1, 2))), (0, 1));
        // Full: the last slot.
        assert_eq!(select_slot((6, 6), 6, 6, None), (5, 6));
        // Selections and empty values are kept.
        assert_eq!(select_slot((1, 3), 4, 6, None), (1, 3));
        assert_eq!(select_slot((0, 0), 0, 6, None), (0, 0));
    }
}
