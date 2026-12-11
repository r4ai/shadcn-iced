//! Text composed with an input method editor (IME), like the Japanese,
//! Chinese and Korean ones.
//!
//! While a text is being composed (the reading typed, then converted), the
//! keys belong to the IME: <kbd>Enter</kbd> commits the conversion,
//! <kbd>Escape</kbd> cancels it, the arrows and <kbd>Space</kbd> pick a
//! candidate and <kbd>Backspace</kbd> edits the reading. Most platforms keep
//! those keys from the application, but some input methods still report
//! them.
//!
//! [`Composition`] wraps a text input: it tells when its input composes and
//! keeps the keys from it meanwhile. The widgets handling keys of their own
//! (a listbox, a dialog closing on <kbd>Escape</kbd>, the focus trap of
//! <kbd>Tab</kbd>...) ignore them while [`is_composing`].
//!
//! ```no_run
//! # use shadcn_iced_core::primitive::composition::composition;
//! # #[derive(Clone)] enum Message { Name(String) }
//! # fn view(name: &str) -> iced::Element<'_, Message> {
//! composition(iced::widget::text_input("Name", name).on_input(Message::Name)).into()
//! # }
//! ```
use super::focus;
use iced::advanced::input_method;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::{Element, Event, Length, Rectangle, Size, Vector, keyboard, mouse, touch, window};

use std::cell::Cell;

thread_local! {
    /// Whether a focused input is composing a text.
    static COMPOSING: Cell<bool> = const { Cell::new(false) };
}

/// Whether a focused text input is composing a text with an IME: the keys
/// pressed belong to the IME until it commits or cancels the text.
pub fn is_composing() -> bool {
    COMPOSING.get()
}

/// Whether `event` is a key for the IME, composing a text: the widgets
/// handling keys ignore it.
pub fn is_for_ime(event: &Event) -> bool {
    is_composing()
        && matches!(
            event,
            Event::Keyboard(
                keyboard::Event::KeyPressed { .. } | keyboard::Event::KeyReleased { .. }
            )
        )
}

/// Whether the text input is composing after `event`, if it tells.
fn composing_after(event: &Event) -> Option<bool> {
    match event {
        Event::InputMethod(input_method::Event::Preedit(content, _)) => Some(!content.is_empty()),
        Event::InputMethod(input_method::Event::Commit(_) | input_method::Event::Closed)
        | Event::Window(window::Event::Unfocused) => Some(false),
        // A press commits the composition, or leaves it (and the focus).
        Event::Mouse(mouse::Event::ButtonPressed(_))
        | Event::Touch(touch::Event::FingerPressed { .. }) => Some(false),
        _ => None,
    }
}

/// A text input, kept from the keys of the IME while it composes. See the
/// [module documentation](self).
pub struct Composition<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    select_on_tab: bool,
}

impl<Message, Theme, Renderer> Composition<'_, Message, Theme, Renderer> {
    /// Selects the whole text when <kbd>Tab</kbd> (or
    /// <kbd>Shift</kbd>+<kbd>Tab</kbd>) moves the focus to the input, like
    /// browsers do for an `<input>` (not a `<textarea>`), so that typing
    /// replaces it.
    pub fn select_on_tab(mut self, select: bool) -> Self {
        self.select_on_tab = select;
        self
    }
}

/// Wraps a text input in a [`Composition`].
pub fn composition<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Composition<'a, Message, Theme, Renderer> {
    Composition {
        content: content.into(),
        select_on_tab: false,
    }
}

#[derive(Debug, Default)]
struct State {
    /// Whether the input is composing.
    composing: bool,
    /// Whether the input was focused, to notice when it gets the focus.
    focused: bool,
    /// Whether <kbd>Tab</kbd> was the last input, which moves the focus.
    tab: bool,
}

impl Drop for State {
    /// An input removed while it composes (with its dialog, or by the
    /// application) ends its composition: no event would tell it.
    fn drop(&mut self) {
        if self.composing {
            let _ = COMPOSING.try_with(|composing| composing.set(false));
        }
    }
}

impl<Message, Theme, Renderer> Composition<'_, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    /// Selects the text of the input once <kbd>Tab</kbd> moved the focus to
    /// it: the operation moving the focus runs after the key, so the input
    /// notices the focus on the next event.
    fn select_if_tabbed_into(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        renderer: &Renderer,
    ) {
        let focused =
            focus::is_focus_within(&mut self.content, &mut tree.children[0], layout, renderer);
        let state = tree.state.downcast_mut::<State>();

        if focused && !state.focused && state.tab {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut SelectAll,
            );
        }

        let state = tree.state.downcast_mut::<State>();
        state.focused = focused;

        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Tab),
                ..
            }) => state.tab = true,
            Event::Keyboard(keyboard::Event::KeyPressed { .. })
            | Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => state.tab = false,
            _ => {}
        }
    }
}

/// Selects the whole text of the text inputs.
struct SelectAll;

impl Operation for SelectAll {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text_input(
        &mut self,
        _id: Option<&iced::advanced::widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn iced::advanced::widget::operation::TextInput,
    ) {
        state.select_all();
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Composition<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        if self.select_on_tab {
            self.select_if_tabbed_into(tree, event, layout, renderer);
        }

        let composing = tree.state.downcast_ref::<State>().composing;

        // The keys of the IME are not for the input.
        if composing
            && matches!(
                event,
                Event::Keyboard(
                    keyboard::Event::KeyPressed { .. } | keyboard::Event::KeyReleased { .. }
                )
            )
        {
            shell.capture_event();
            return;
        }

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        let told = composing_after(event);

        // The end of a composition ends it for every input, also when the
        // one that composed is gone (closed with its dialog): nothing else
        // would tell.
        if told == Some(false) {
            tree.state.downcast_mut::<State>().composing = false;
            COMPOSING.set(false);
            return;
        }

        let after = match told {
            // Only the focused input composes.
            Some(true) => Some(focus::is_focus_within(
                &mut self.content,
                &mut tree.children[0],
                layout,
                renderer,
            )),
            Some(false) => Some(false),
            // The input composing lost the focus (to an operation).
            None if composing
                && matches!(event, Event::Window(window::Event::RedrawRequested(_))) =>
            {
                (!focus::is_focus_within(
                    &mut self.content,
                    &mut tree.children[0],
                    layout,
                    renderer,
                ))
                .then_some(false)
            }
            None => None,
        };

        if let Some(after) = after {
            let state = tree.state.downcast_mut::<State>();

            // Another input may be composing: only the change is told.
            if state.composing != after {
                state.composing = after;
                COMPOSING.set(after);
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<Composition<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(composition: Composition<'a, Message, Theme, Renderer>) -> Self {
        Element::new(composition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preedit_tells_the_composition() {
        let preedit = |content: &str| {
            Event::InputMethod(input_method::Event::Preedit(content.to_owned(), None))
        };

        assert_eq!(composing_after(&preedit("にほ")), Some(true));
        assert_eq!(composing_after(&preedit("")), Some(false));
        assert_eq!(
            composing_after(&Event::InputMethod(input_method::Event::Commit(
                "日本".to_owned()
            ))),
            Some(false)
        );
        assert_eq!(
            composing_after(&Event::InputMethod(input_method::Event::Opened)),
            None
        );
        assert_eq!(
            composing_after(&Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left
            ))),
            Some(false)
        );
    }

    #[test]
    fn an_input_removed_while_composing_ends_its_composition() {
        COMPOSING.set(true);
        let composing = State {
            composing: true,
            ..State::default()
        };
        drop(State::default());
        assert!(is_composing());

        drop(composing);
        assert!(!is_composing());
    }

    // The null renderer of iced (`()`) is only built with debug assertions.
    #[cfg(debug_assertions)]
    #[test]
    fn the_end_of_a_composition_is_told_by_any_input() {
        use iced::advanced::clipboard;
        use iced::widget::Space;

        // The input that composed is gone: another one is told the end.
        COMPOSING.set(true);

        let mut other: Composition<'static, (), iced::Theme, ()> = composition(Space::new());
        let mut tree = Tree::new(&other as &dyn Widget<(), iced::Theme, ()>);
        let node = other.layout(&mut tree, &(), &layout::Limits::new(Size::ZERO, Size::ZERO));
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);

        other.update(
            &mut tree,
            &Event::InputMethod(input_method::Event::Closed),
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::default(),
        );

        assert!(!is_composing());
    }
}
