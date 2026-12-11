//! Two panes separated by a draggable divider.
//!
//! [`Split`] is the headless building block behind resizable panel groups.
//! It remembers the position of the divider by itself, unless you control it
//! with [`Split::ratio`] and [`Split::on_resize`].
//!
//! The divider is focusable, like the `separator` of an ARIA window
//! splitter: once focused (with <kbd>Tab</kbd> or a click), the arrow keys
//! of its axis move it by 5% and <kbd>Home</kbd>/<kbd>End</kbd> move it to
//! its limits.
//!
//! A finger drags the divider too, and grabs it from a little farther than
//! the mouse ([`pointer::TOUCH_SLOP`]), since the 1px line is hard to hit:
//! like the `touch-action: none` of the handles of react-resizable-panels,
//! the drag follows the finger that started it and ignores the others.
use super::pointer::{self, Pointer};
use crate::math;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, operation, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::keyboard::{self, key};
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Rectangle, Size, Vector, border,
    mouse, touch,
};

/// How much the arrow keys move the divider, as a ratio of the total size.
const KEYBOARD_STEP: f32 = 0.05;

/// The direction in which the panes are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Axis {
    /// Side by side, with a vertical divider.
    #[default]
    Horizontal,
    /// Stacked, with a horizontal divider.
    Vertical,
}

/// The look of the divider of a [`Split`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    /// The color of the divider line.
    pub divider: Color,
    /// The color of the line while hovered or dragged.
    pub divider_active: Color,
    /// The background of the grip, if displayed.
    pub grip: Color,
    /// The border of the grip.
    pub grip_border: Color,
    /// The ring drawn around the divider while it is focused with the
    /// keyboard (`focus-visible:ring-1`), if any.
    pub focus_ring: Option<Color>,
}

/// Two panes separated by a draggable divider.
pub struct Split<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    first: Element<'a, Message, Theme, Renderer>,
    second: Element<'a, Message, Theme, Renderer>,
    axis: Axis,
    ratio: Option<f32>,
    default_ratio: f32,
    min_ratio: f32,
    max_ratio: f32,
    grip: bool,
    width: Length,
    height: Length,
    on_resize: Option<Box<dyn Fn(f32) -> Message + 'a>>,
    style: Box<dyn Fn(&Theme) -> Style + 'a>,
}

impl<'a, Message, Theme, Renderer> Split<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    /// Creates a [`Split`] with two panes.
    pub fn new(
        first: impl Into<Element<'a, Message, Theme, Renderer>>,
        second: impl Into<Element<'a, Message, Theme, Renderer>>,
        style: impl Fn(&Theme) -> Style + 'a,
    ) -> Self {
        Self {
            first: first.into(),
            second: second.into(),
            axis: Axis::Horizontal,
            ratio: None,
            default_ratio: 0.5,
            min_ratio: 0.1,
            max_ratio: 0.9,
            grip: false,
            width: Length::Fill,
            height: Length::Fill,
            on_resize: None,
            style: Box::new(style),
        }
    }

    /// Sets the axis.
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Controls the size of the first pane, as a ratio of the total size.
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.ratio = Some(ratio);
        self
    }

    /// Sets the initial ratio of a self-managed [`Split`].
    pub fn default_ratio(mut self, ratio: f32) -> Self {
        self.default_ratio = ratio;
        self
    }

    /// Sets the bounds of the ratio, in either order. A `NaN` bound is no
    /// bound.
    pub fn limits(mut self, min: f32, max: f32) -> Self {
        self.min_ratio = min;
        self.max_ratio = max;
        self
    }

    /// Shows a grip on the divider (`withHandle`).
    pub fn grip(mut self, grip: bool) -> Self {
        self.grip = grip;
        self
    }

    /// Sets the message produced while dragging the divider.
    pub fn on_resize(mut self, f: impl Fn(f32) -> Message + 'a) -> Self {
        self.on_resize = Some(Box::new(f));
        self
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

#[derive(Debug)]
struct State {
    ratio: f32,
    /// The pointer dragging the divider, if any.
    dragging: Option<Pointer>,
    /// The distance from the center of the divider to the pointer when the
    /// drag started, kept while dragging.
    grab: f32,
    focused: bool,
    /// Whether the focus came from the keyboard (`:focus-visible`).
    focus_visible: bool,
}

impl operation::Focusable for State {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
        self.focus_visible = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
        self.focus_visible = false;
    }
}

const HIT: f32 = 8.0;

impl<Message, Theme, Renderer> Split<'_, Message, Theme, Renderer> {
    fn current(&self, state: &State) -> f32 {
        self.clamp(self.ratio.unwrap_or(state.ratio))
    }

    /// Keeps a ratio within the limits, and within the panes.
    fn clamp(&self, ratio: f32) -> f32 {
        let (min, max) = self.bounds();

        math::clamp(ratio, min, max)
    }

    /// The limits of the ratio, ordered, within `0..=1`.
    fn bounds(&self) -> (f32, f32) {
        let min = math::clamp(self.min_ratio, 0.0, 1.0);
        let max = math::clamp(self.max_ratio, 0.0, 1.0);
        // A `NaN` bound is no bound.
        let min = if self.min_ratio.is_nan() { 0.0 } else { min };
        let max = if self.max_ratio.is_nan() { 1.0 } else { max };

        (min.min(max), max.max(min))
    }

    fn divider(&self, bounds: Rectangle, ratio: f32) -> Rectangle {
        match self.axis {
            Axis::Horizontal => Rectangle {
                x: bounds.x + (bounds.width - 1.0) * ratio + 0.5 - HIT / 2.0,
                y: bounds.y,
                width: HIT,
                height: bounds.height,
            },
            Axis::Vertical => Rectangle {
                x: bounds.x,
                y: bounds.y + (bounds.height - 1.0) * ratio + 0.5 - HIT / 2.0,
                width: bounds.width,
                height: HIT,
            },
        }
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Split<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            ratio: self.default_ratio,
            dragging: None,
            grab: 0.0,
            focused: false,
            focus_visible: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.first), Tree::new(&self.second)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.first.as_widget(), self.second.as_widget()]);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let ratio = self.current(tree.state.downcast_ref::<State>());
        let size = limits.resolve(self.width, self.height, Size::ZERO);

        let (first, second, offset) = match self.axis {
            // The ratio is the share of the first pane in the space left by
            // the 1px divider, like the percentages of react-resizable-panels.
            // Without room for the divider, the panes are empty.
            Axis::Horizontal => {
                let space = (size.width - 1.0).max(0.0);
                let first = space * ratio;
                (
                    Size::new(first, size.height),
                    Size::new(space - first, size.height),
                    Vector::new(first + 1.0, 0.0),
                )
            }
            Axis::Vertical => {
                let space = (size.height - 1.0).max(0.0);
                let first = space * ratio;
                (
                    Size::new(size.width, first),
                    Size::new(size.width, space - first),
                    Vector::new(0.0, first + 1.0),
                )
            }
        };

        let first = self.first.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(first, first),
        );

        let second = self
            .second
            .as_widget_mut()
            .layout(
                &mut tree.children[1],
                renderer,
                &layout::Limits::new(second, second),
            )
            .move_to(Point::ORIGIN + offset);

        layout::Node::with_children(size, vec![first, second])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let mut children = layout.children();
        let first = children.next().unwrap();
        let second = children.next().unwrap();

        let ratio = self.current(tree.state.downcast_ref::<State>());
        let divider = self.divider(layout.bounds(), ratio);

        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            self.first
                .as_widget_mut()
                .operate(&mut tree.children[0], first, renderer, operation);
            // The divider comes between the panes in the focus order.
            operation.focusable(None, divider, tree.state.downcast_mut::<State>());
            self.second
                .as_widget_mut()
                .operate(&mut tree.children[1], second, renderer, operation);
        });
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
        let bounds = layout.bounds();
        let ratio = self.current(tree.state.downcast_ref::<State>());
        let divider = self.divider(bounds, ratio);

        pointer::observe(event);

        // Where the pointer that drags the divider is, on an event about it.
        // The cursor follows the fingers, and is translated by the
        // scrollables around, unlike the positions of touch events.
        let dragged = |dragging: Option<Pointer>| match (dragging?, event) {
            (Pointer::Mouse, Event::Mouse(mouse::Event::CursorMoved { .. })) => cursor.position(),
            (Pointer::Finger(finger), Event::Touch(touch::Event::FingerMoved { id, .. }))
                if *id == finger =>
            {
                cursor.position()
            }
            _ => None,
        };

        // Whether the pointer that drags the divider was released.
        let released = |dragging: Option<Pointer>| match (dragging, event) {
            (
                Some(Pointer::Mouse),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ) => true,
            (
                Some(Pointer::Finger(finger)),
                Event::Touch(
                    touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
                ),
            ) => *id == finger,
            _ => false,
        };

        // A press that grabs the divider: a finger from a little farther.
        let grabbed = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => cursor
                .position_over(divider)
                .map(|position| (Pointer::Mouse, position)),
            Event::Touch(touch::Event::FingerPressed { id, .. }) => cursor
                .position_over(divider.expand(pointer::TOUCH_SLOP))
                .map(|position| (Pointer::Finger(*id), position)),
            _ => None,
        };

        {
            let state = tree.state.downcast_mut::<State>();

            if state.dragging.is_none()
                && let Some((by, position)) = grabbed
            {
                let center = divider.center();

                state.dragging = Some(by);
                state.grab = match self.axis {
                    Axis::Horizontal => position.x - center.x,
                    Axis::Vertical => position.y - center.y,
                };
                state.focused = true;
                state.focus_visible = false;
                shell.capture_event();
                shell.request_redraw();
                return;
            }

            // The drag ends with its own pointer, also when the system takes
            // the finger (a `pointercancel`).
            if released(state.dragging) {
                state.dragging = None;
                shell.capture_event();
                shell.request_redraw();
                return;
            }

            // Other fingers neither move nor end the drag.
            if let Some(position) = dragged(state.dragging) {
                // The space of the panes, without the divider: none leaves
                // the divider where it is.
                let (offset, space) = match self.axis {
                    Axis::Horizontal => (position.x - bounds.x, bounds.width - 1.0),
                    Axis::Vertical => (position.y - bounds.y, bounds.height - 1.0),
                };
                let next = if space > 0.0 {
                    self.clamp((offset - state.grab - 0.5) / space)
                } else {
                    ratio
                };

                if self.ratio.is_none() {
                    state.ratio = next;
                    shell.invalidate_layout();
                }

                if let Some(on_resize) = &self.on_resize {
                    shell.publish(on_resize(next));
                }

                shell.request_redraw();
                shell.capture_event();
                return;
            }

            match event {
                Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
                    if state.focused =>
                {
                    state.focused = false;
                    state.focus_visible = false;
                    shell.request_redraw();
                }
                Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if state.focused => {
                    // From where the divider is, not from a ratio out of
                    // bounds.
                    let current = ratio;
                    let next = match (key.as_ref(), self.axis) {
                        (keyboard::Key::Named(key::Named::ArrowRight), Axis::Horizontal)
                        | (keyboard::Key::Named(key::Named::ArrowDown), Axis::Vertical) => {
                            Some(current + KEYBOARD_STEP)
                        }
                        (keyboard::Key::Named(key::Named::ArrowLeft), Axis::Horizontal)
                        | (keyboard::Key::Named(key::Named::ArrowUp), Axis::Vertical) => {
                            Some(current - KEYBOARD_STEP)
                        }
                        (keyboard::Key::Named(key::Named::Home), _) => Some(self.bounds().0),
                        (keyboard::Key::Named(key::Named::End), _) => Some(self.bounds().1),
                        _ => None,
                    };

                    if let Some(next) = next {
                        let next = self.clamp(next);

                        if self.ratio.is_none() {
                            state.ratio = next;
                            shell.invalidate_layout();
                        }

                        if let Some(on_resize) = &self.on_resize {
                            shell.publish(on_resize(next));
                        }

                        shell.request_redraw();
                        shell.capture_event();
                        return;
                    }
                }
                _ => {}
            }
        }

        let mut children = layout.children();
        let first = children.next().unwrap();
        let second = children.next().unwrap();

        self.first.as_widget_mut().update(
            &mut tree.children[0],
            event,
            first,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        self.second.as_widget_mut().update(
            &mut tree.children[1],
            event,
            second,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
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
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let ratio = self.current(state);
        let mut children = layout.children();
        let first = children.next().unwrap();
        let second = children.next().unwrap();

        for (element, tree, layout) in [
            (&self.first, &tree.children[0], first),
            (&self.second, &tree.children[1], second),
        ] {
            // A layer does not clip to the one it is in: clipped to the
            // viewport too, the pane stays inside a scroll area.
            let Some(clip) = layout.bounds().intersection(viewport) else {
                continue;
            };

            renderer.with_layer(clip, |renderer| {
                element
                    .as_widget()
                    .draw(tree, renderer, theme, style, layout, cursor, viewport);
            });
        }

        let appearance = (self.style)(theme);
        let active =
            state.dragging.is_some() || pointer::is_hovered(cursor, self.divider(bounds, ratio));

        let line = match self.axis {
            // Snapped to the pixels, like the 1px handle in a browser, so
            // that neither it nor its ring is blurred across two pixels.
            Axis::Horizontal => Rectangle {
                x: (first.bounds().x + first.bounds().width).round(),
                y: bounds.y,
                width: 1.0,
                height: bounds.height,
            },
            Axis::Vertical => Rectangle {
                x: bounds.x,
                y: (first.bounds().y + first.bounds().height).round(),
                width: bounds.width,
                height: 1.0,
            },
        };

        if state.focused
            && state.focus_visible
            && let Some(ring) = appearance.focus_ring
        {
            // `ring-1`, a shadow around the line and not under it: the
            // translucent line is not blended over it. Like the group of
            // react-resizable-panels (`overflow: hidden`), the panels clip
            // it, at their ends.
            if let Some(clip) = bounds.intersection(viewport) {
                renderer.with_layer(clip, |renderer| {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: line.expand(1.0),
                            border: Border {
                                color: ring,
                                width: 1.0,
                                radius: border::radius(0),
                            },
                            ..renderer::Quad::default()
                        },
                        Background::Color(Color::TRANSPARENT),
                    );
                });
            }
        }

        renderer.fill_quad(
            renderer::Quad {
                bounds: line,
                ..renderer::Quad::default()
            },
            Background::Color(if active {
                appearance.divider_active
            } else {
                appearance.divider
            }),
        );

        if self.grip {
            let (width, height) = match self.axis {
                Axis::Horizontal => (12.0, 16.0),
                Axis::Vertical => (16.0, 12.0),
            };
            let center = line.center();

            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle {
                        x: center.x - width / 2.0,
                        y: center.y - height / 2.0,
                        width,
                        height,
                    },
                    border: Border {
                        color: appearance.grip_border,
                        width: 1.0,
                        radius: border::radius(2),
                    },
                    ..renderer::Quad::default()
                },
                Background::Color(appearance.grip),
            );

            // Six dots, like Lucide's `grip-vertical`.
            for i in 0..3 {
                for j in 0..2 {
                    let (dx, dy) = match self.axis {
                        Axis::Horizontal => (j as f32 * 4.0 - 2.0, i as f32 * 4.0 - 4.0),
                        Axis::Vertical => (i as f32 * 4.0 - 4.0, j as f32 * 4.0 - 2.0),
                    };

                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: center.x + dx - 0.75,
                                y: center.y + dy - 0.75,
                                width: 1.5,
                                height: 1.5,
                            },
                            border: border::rounded(1),
                            ..renderer::Quad::default()
                        },
                        Background::Color(appearance.divider_active),
                    );
                }
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();

        if state.dragging.is_some()
            || pointer::is_hovered(cursor, self.divider(bounds, self.current(state)))
        {
            return match self.axis {
                Axis::Horizontal => mouse::Interaction::ResizingHorizontally,
                Axis::Vertical => mouse::Interaction::ResizingVertically,
            };
        }

        let mut children = layout.children();
        let first = children.next().unwrap();
        let second = children.next().unwrap();

        self.first
            .as_widget()
            .mouse_interaction(&tree.children[0], first, cursor, viewport, renderer)
            .max(self.second.as_widget().mouse_interaction(
                &tree.children[1],
                second,
                cursor,
                viewport,
                renderer,
            ))
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let mut children = layout.children();
        let first = children.next().unwrap();
        let second = children.next().unwrap();
        let (a, b) = tree.children.split_at_mut(1);

        let overlays: Vec<_> = self
            .first
            .as_widget_mut()
            .overlay(&mut a[0], first, renderer, viewport, translation)
            .into_iter()
            .chain(self.second.as_widget_mut().overlay(
                &mut b[0],
                second,
                renderer,
                viewport,
                translation,
            ))
            .collect();

        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

impl<'a, Message, Theme, Renderer> From<Split<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(widget: Split<'a, Message, Theme, Renderer>) -> Self {
        Element::new(widget)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::space;

    fn split(min: f32, max: f32) -> Split<'static, ()> {
        Split::new(space(), space(), |_: &iced::Theme| Style {
            divider: Color::BLACK,
            divider_active: Color::BLACK,
            grip: Color::BLACK,
            grip_border: Color::BLACK,
            focus_ring: None,
        })
        .limits(min, max)
    }

    #[test]
    fn limits_in_any_order_or_nan_do_not_panic() {
        assert_eq!(split(0.1, 0.9).clamp(0.95), 0.9);
        assert_eq!(split(0.9, 0.1).clamp(0.95), 0.9);
        assert_eq!(split(0.9, 0.1).clamp(0.05), 0.1);
        assert_eq!(split(f32::NAN, 0.8).clamp(0.0), 0.0);
        assert_eq!(split(f32::NAN, 0.8).clamp(0.9), 0.8);
        assert_eq!(split(0.2, f32::NAN).clamp(1.5), 1.0);
        assert_eq!(split(0.2, 0.8).clamp(f32::NAN), 0.2);
        // Within the panes.
        assert_eq!(split(-1.0, 2.0).clamp(-0.5), 0.0);
        assert_eq!(split(-1.0, 2.0).clamp(1.5), 1.0);
        assert_eq!(split(-1.0, 2.0).bounds(), (0.0, 1.0));
    }

    // The null renderer of iced (`()`) is only built with debug assertions.
    #[cfg(debug_assertions)]
    #[test]
    fn panes_without_room_for_the_divider_are_empty() {
        for (width, ratio) in [(0.0, 0.5), (0.5, 0.5), (1.0, 0.3), (0.5, 1.0)] {
            let mut split: Split<'static, (), iced::Theme, ()> =
                Split::new(space(), space(), |_: &iced::Theme| Style {
                    divider: Color::BLACK,
                    divider_active: Color::BLACK,
                    grip: Color::BLACK,
                    grip_border: Color::BLACK,
                    focus_ring: None,
                })
                .ratio(ratio);
            let mut tree = Tree::new(&split as &dyn Widget<(), iced::Theme, ()>);
            let size = Size::new(width, 100.0);
            let node = split.layout(&mut tree, &(), &layout::Limits::new(size, size));

            for pane in node.children() {
                assert!(
                    pane.size().width >= 0.0,
                    "{width} {ratio}: {:?}",
                    pane.size()
                );
            }
        }
    }
}
