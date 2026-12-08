//! A container that behaves like an HTML `<label>` around its control.
//!
//! In browsers, clicking the label of a control (`<label for>` or a label
//! wrapping it) focuses the control and, for checkboxes, radios and
//! switches, toggles it. [`Labelled`] does the same for the controls it
//! contains: a click on it that no descendant handles focuses its first
//! control (a focusable [`Pressable`](super::Pressable), a text input, ...)
//! and presses it.
use super::focus::Focus;
use super::pointer::{Gesture, Press};
use iced::Renderer;
use iced::Theme;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Id, Meta, Operation, Tree, Widget, operation, tree};
use iced::advanced::{Shell, overlay};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

use std::any::Any;

/// A container behaving like the `<label>` of the controls it contains.
pub struct Labelled<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    width: Length,
    height: Length,
}

impl<'a, Message, Theme, Renderer> Labelled<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    /// Wraps the given content, which contains the label and its control.
    pub fn new(
        content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        let content: Element<'a, Message, Theme, Renderer> = content._boxed();
        let size = content.size();

        Self {
            content,
            width: fluid(size.width),
            height: fluid(size.height),
        }
    }

    /// Sets the width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }
}

#[derive(Debug, Default)]
struct State {
    /// The press of the pointer on the label, until it is released.
    press: Option<Press>,
}

/// Focuses the first control it finds and, if `activate`, asks it to
/// activate itself.
struct FocusControl {
    activate: bool,
    found: bool,
}

// TODO(port): 0.14 `Length::fluid()` knew only Fill/FillPortion/Shrink/Fixed;
// HEAD's Fit/Bounded/Fluid pass through unchanged here.
fn fluid(length: Length) -> Length {
    match length {
        Length::Fill | Length::FillPortion(_) => Length::Fill,
        Length::Fixed(_) => Length::Shrink,
        other => other,
    }
}

impl Operation for FocusControl {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if !self.found {
            operate(self);
        }
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if self.found {
            return;
        }

        if let Some(focus) = state.downcast_mut::<Focus>() {
            focus.focus_with_pointer();

            if self.activate {
                focus.request_activation();
            }

            self.found = true;
        }
    }

    fn focusable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        state: &mut dyn operation::Focusable,
    ) {
        // Other focusable widgets, e.g. text inputs.
        if !self.found {
            state.focus();
            self.found = true;
        }
    }
}

impl<'a, Message, Theme, Renderer> Meta for Labelled<'a, Message, Theme, Renderer> {}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Labelled<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        let limits = limits.width(self.width).height(self.height);

        self.content
            .layout(&mut tree.children[0], renderer, &limits);

        tree.size = limits.resolve(self.width, self.height, tree.children[0].size);
        tree.children[0].translation = Vector::ZERO;
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let content_layout = layout.iter(&tree.children).next().unwrap().0;

        operation.container(None, layout.bounds(), viewport);
        operation.traverse(&mut |operation| {
            self.content.operate(
                &mut tree.children[0],
                content_layout,
                viewport,
                renderer,
                operation,
            );
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let content_layout = layout.iter(&tree.children).next().unwrap().0;

        self.content.update(
            &mut tree.children[0],
            event,
            content_layout,
            cursor,
            renderer,
            shell,
            viewport,
        );

        let bounds = layout.bounds();
        let over = cursor.is_over(bounds);
        let state = tree.state.downcast_mut::<State>();

        // Only the finger (or the mouse button) that pressed the label
        // clicks it; other fingers are ignored.
        let (activate, started) = match &mut state.press {
            None => match Press::start(event, cursor, |_| over) {
                Some(press) if !shell.is_event_captured() => (false, Some(press)),
                _ => return,
            },
            Some(press) => match press.update(event, cursor) {
                Some(Gesture::Tapped(position)) => {
                    // A mouse clicks where it is released, a finger where it
                    // lifts.
                    let inside = if press.is_touch() {
                        bounds.contains(position)
                    } else {
                        over
                    };

                    state.press = None;

                    if !inside || shell.is_event_captured() {
                        return;
                    }

                    (true, None)
                }
                Some(Gesture::Released) => {
                    state.press = None;
                    return;
                }
                _ => return,
            },
        };

        // A press focuses the control (and keeps it focused, since the
        // control itself blurs when pressed outside), a click activates it.
        let mut operation = FocusControl {
            activate,
            found: false,
        };

        self.content.operate(
            &mut tree.children[0],
            content_layout,
            viewport,
            renderer,
            &mut operation,
        );

        if operation.found {
            tree.state.downcast_mut::<State>().press = started;

            // A finger may scroll a scrollable around instead: its press is
            // left to it, and its tap is captured when it lifts.
            if !started.is_some_and(|press| press.is_touch()) {
                shell.capture_event();
            }

            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let child = layout.iter(&tree.children).next().unwrap().0;

        self.content.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            child,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let child = layout.iter(&tree.children).next().unwrap().0;

        self.content
            .mouse_interaction(&tree.children[0], child, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, Renderer>> {
        let child = layout.iter(&tree.children).next().unwrap().0;

        self.content.overlay(
            &mut tree.children[0],
            child,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<Labelled<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(widget: Labelled<'a, Message, Theme, Renderer>) -> Self {
        widget._boxed()
    }
}

/// Creates a new [`Labelled`].
pub fn labelled<'a, Message, Theme, Renderer>(
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
) -> Labelled<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    Labelled::new(content)
}
