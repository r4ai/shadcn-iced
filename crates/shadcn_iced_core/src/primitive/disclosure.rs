//! A trigger that shows and hides some content.
//!
//! [`Disclosure`] is the headless building block behind collapsibles and
//! accordions. It keeps track of whether it is open by itself (clicking the
//! trigger toggles it) unless you control it with [`Disclosure::open`].
//!
//! Since triggers usually look different when open (e.g. a rotated chevron),
//! it takes one trigger element per state.
//!
//! When its trigger contains a focused control (e.g. a focusable
//! [`Pressable`](super::Pressable) without a message of its own),
//! <kbd>Enter</kbd> and <kbd>Space</kbd> toggle it too.
use super::focus::{self, Focus};
use super::pointer::{self, Gesture, Press};
use crate::animation::{self, Transition};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Shell, overlay};
use iced::keyboard::{self, key::Named};

use iced::Renderer;
use iced::Theme;
use iced::time::Instant;
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse, window};

/// A trigger that shows and hides some content.
pub struct Disclosure<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    closed: Element<'a, Message, Theme, Renderer>,
    opened: Element<'a, Message, Theme, Renderer>,
    content: Element<'a, Message, Theme, Renderer>,
    open: Option<bool>,
    default_open: bool,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    spacing: f32,
    width: Length,
    disabled: bool,
}

impl<'a, Message, Theme, Renderer> Disclosure<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    /// Creates a [`Disclosure`] with a trigger for each state and the content
    /// shown when open.
    pub fn new(
        closed: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
        opened: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
        content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        Self {
            closed: closed._boxed(),
            opened: opened._boxed(),
            content: content._boxed(),
            open: None,
            default_open: false,
            on_toggle: None,
            spacing: 0.0,
            width: Length::Fill,
            disabled: false,
        }
    }

    /// Controls whether the content is shown from your application.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets whether a self-managed [`Disclosure`] starts open.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Sets the message produced when the trigger is pressed, with the
    /// requested state.
    pub fn on_toggle(mut self, f: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }

    /// Sets the space between the trigger and the content.
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Sets the width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Prevents the trigger from toggling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Debug)]
struct State {
    open: bool,
    /// The press of the pointer on the trigger, until it is released.
    press: Option<Press>,
    /// Whether <kbd>Space</kbd> went down on the focused trigger: it toggles
    /// when released.
    space: bool,
    presence: Transition,
    /// The progress of the animation when the layout was last computed.
    laid_out: f32,
    /// Whether the open trigger was laid out last.
    laid_out_open: bool,
    /// The focus of the controls of the trigger that was replaced by the
    /// trigger of the given state, to hand over to it.
    focus: Option<(bool, Vec<Focus>)>,
    /// Whether the application kept a controlled disclosure as it was
    /// after a toggle: the trigger gets its focus back.
    refused: bool,
}

impl<'a, Message, Theme, Renderer> Disclosure<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    fn is_open(&self, state: &State) -> bool {
        self.open.unwrap_or(state.open)
    }

    /// Toggles the disclosure (or asks the application to), handing the
    /// focus of the current trigger over to the other one.
    fn toggle(
        &mut self,
        tree: &mut Tree,
        trigger: Layout,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        open: bool,
    ) {
        let next = !open;
        let mut states = Vec::new();

        let (element, trigger_tree) = if open {
            (&mut self.opened, &mut tree.children[1])
        } else {
            (&mut self.closed, &mut tree.children[0])
        };

        focus::for_each_control(element, trigger_tree, trigger, renderer, |_, focus| {
            states.push(*focus);
            focus.blur();
        });

        let state = tree.state.downcast_mut::<State>();
        state.focus = Some((next, states));

        if self.open.is_none() {
            state.open = next;
            shell.invalidate_layout();
            shell.request_redraw();
        }

        if let Some(on_toggle) = &self.on_toggle {
            shell.publish(on_toggle(next));
        }
    }
}

impl<'a, Message, Theme, Renderer> iced::advanced::widget::Meta
    for Disclosure<'a, Message, Theme, Renderer>
{
}
impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Disclosure<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        let open = self.open.unwrap_or(self.default_open);

        tree::State::new(State {
            open: self.default_open,
            press: None,
            space: false,
            presence: Transition::new(if open { 1.0 } else { 0.0 }),
            laid_out: if open { 1.0 } else { 0.0 },
            laid_out_open: open,
            focus: None,
            refused: false,
        })
    }

    fn diff(&mut self, tree: &mut Tree) {
        // The view after a toggle: a controlled disclosure that did not
        // change refused it.
        if let Some(open) = self.open {
            let state = tree.state.downcast_mut::<State>();

            if state
                .focus
                .as_ref()
                .is_some_and(|(target, _)| *target != open)
            {
                state.refused = true;
            }
        }

        tree.diff_children(&mut [&mut self.closed, &mut self.opened, &mut self.content]);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        let open = self.is_open(tree.state.downcast_ref::<State>());
        let limits = limits.width(self.width).height(Length::Shrink);
        let now = Instant::now();

        let (visible, progress) = {
            let state = tree.state.downcast_mut::<State>();

            // `animate-accordion-down` / `animate-accordion-up`, with the
            // `ease-out` keyword of CSS (not Tailwind's)
            state.presence.go(
                if open { 1.0 } else { 0.0 },
                animation::NORMAL,
                animation::css_ease_out,
                now,
            );

            let progress = state.presence.value(now);
            state.laid_out = progress;
            state.laid_out_open = open;

            (open || state.presence.is_animating(now), progress)
        };

        // TODO(port): in HEAD a `Layout`'s children are synthesized from
        // the sizes/translations stored in `tree.children`, so a slot that
        // is not laid out (the inactive trigger, the hidden content) must
        // be zeroed here instead of being omitted from a `layout::Node`.
        // Presence of the content is later detected by a nonzero size
        // (see `content_layout`); a legitimately zero-sized content would
        // be treated as absent.
        let active = if open { 1 } else { 0 };

        tree.children[1 - active].size = Size::ZERO;
        tree.children[1 - active].translation = Vector::ZERO;

        if !visible {
            tree.children[2].size = Size::ZERO;
            tree.children[2].translation = Vector::ZERO;
        }

        if open {
            self.opened.layout(&mut tree.children[1], renderer, &limits);
        } else {
            self.closed.layout(&mut tree.children[0], renderer, &limits);
        }

        tree.children[active].translation = Vector::ZERO;

        let trigger_height = tree.children[active].size.height;
        let mut width = tree.children[active].size.width;
        let mut height = trigger_height;

        if visible {
            self.content
                .layout(&mut tree.children[2], renderer, &limits);
            tree.children[2].translation = Vector::new(0.0, trigger_height + self.spacing);

            width = width.max(tree.children[2].size.width);
            height += (self.spacing + tree.children[2].size.height) * progress;
        }

        tree.size = limits.resolve(self.width, Length::Shrink, Size::new(width, height));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let open = self.is_open(tree.state.downcast_ref::<State>());
        let trigger = trigger_layout(layout, tree, open);
        let content = content_layout(layout, tree);

        operation.container(None, layout.bounds(), viewport);
        operation.traverse(&mut |operation| {
            if open {
                self.opened.operate(
                    &mut tree.children[1],
                    trigger,
                    viewport,
                    renderer,
                    operation,
                );

                if let Some(content) = content {
                    self.content.operate(
                        &mut tree.children[2],
                        content,
                        viewport,
                        renderer,
                        operation,
                    );
                }
            } else {
                self.closed.operate(
                    &mut tree.children[0],
                    trigger,
                    viewport,
                    renderer,
                    operation,
                );
            }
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
        pointer::observe(event);

        let open = self.is_open(tree.state.downcast_ref::<State>());

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let state = tree.state.downcast_ref::<State>();

            if state.presence.is_animating(*now) {
                shell.invalidate_layout();
                shell.request_redraw();
            } else if state.laid_out != state.presence.value(*now) {
                // The layout is still a frame of an animation that has ended.
                shell.invalidate_layout();
                shell.request_redraw();
            }
        }
        let trigger = trigger_layout(layout, tree, open);

        // Once the other trigger is laid out, it takes over the focus; a
        // trigger that stays takes it back.
        let state = tree.state.downcast_mut::<State>();

        if std::mem::take(&mut state.refused) {
            if let Some((_, states)) = state.focus.take_if(|(target, _)| *target != open) {
                let (element, trigger_tree) = if open {
                    (&mut self.opened, &mut tree.children[1])
                } else {
                    (&mut self.closed, &mut tree.children[0])
                };

                focus::for_each_control(
                    element,
                    trigger_tree,
                    trigger,
                    renderer,
                    |index, focus| {
                        if let Some(state) = states.get(index) {
                            *focus = *state;
                        }
                    },
                );

                shell.request_redraw();
            }
        } else if state.laid_out_open == open
            && let Some((_, states)) = state.focus.take_if(|(target, _)| *target == open)
        {
            let (element, trigger_tree) = if open {
                (&mut self.opened, &mut tree.children[1])
            } else {
                (&mut self.closed, &mut tree.children[0])
            };

            focus::for_each_control(element, trigger_tree, trigger, renderer, |index, focus| {
                if let Some(state) = states.get(index) {
                    *focus = *state;
                }
            });

            shell.request_redraw();
        }

        if open {
            self.opened.update(
                &mut tree.children[1],
                event,
                trigger,
                cursor,
                renderer,
                shell,
                viewport,
            );

            if let Some(content) = content_layout(layout, tree) {
                let cursor = content_cursor(tree.state.downcast_ref::<State>(), layout, cursor);

                self.content.update(
                    &mut tree.children[2],
                    event,
                    content,
                    cursor,
                    renderer,
                    shell,
                    viewport,
                );
            }
        } else {
            self.closed.update(
                &mut tree.children[0],
                event,
                trigger,
                cursor,
                renderer,
                shell,
                viewport,
            );
        }

        if shell.is_event_captured() || self.disabled {
            // A press handled by the trigger itself is over.
            let state = tree.state.downcast_mut::<State>();
            state.press = None;
            state.space = false;

            return;
        }

        // <kbd>Enter</kbd> and <kbd>Space</kbd> toggle a disclosure whose
        // trigger holds the focus (e.g. a focusable `Pressable`): like the
        // `<button>` of the trigger, Enter as it goes down, Space as it goes
        // up.
        if let Event::Keyboard(
            keyboard::Event::KeyPressed {
                key: key @ keyboard::Key::Named(Named::Enter | Named::Space),
                ..
            }
            | keyboard::Event::KeyReleased {
                key: key @ keyboard::Key::Named(Named::Space),
                ..
            },
        ) = event
        {
            let released = matches!(event, Event::Keyboard(keyboard::Event::KeyReleased { .. }));

            if released && !tree.state.downcast_ref::<State>().space {
                return;
            }

            let focused = if open {
                focus::is_focus_within(&mut self.opened, &mut tree.children[1], trigger, renderer)
            } else {
                focus::is_focus_within(&mut self.closed, &mut tree.children[0], trigger, renderer)
            };

            let space = *key == keyboard::Key::Named(Named::Space);
            tree.state.downcast_mut::<State>().space = focused && space && !released;

            if focused {
                if released || !space {
                    self.toggle(tree, trigger, renderer, shell, open);
                }

                shell.capture_event();
            }

            return;
        }

        let over_trigger = cursor.is_over(trigger.bounds());
        let state = tree.state.downcast_mut::<State>();

        let Some(press) = &mut state.press else {
            if let Some(press) = Press::start(event, cursor, |_| over_trigger) {
                state.press = Some(press);

                // A finger may scroll a scrollable around instead: its press
                // is left to it, and its tap is captured when it lifts.
                if !press.is_touch() {
                    shell.capture_event();
                }
            }

            return;
        };

        match press.update(event, cursor) {
            Some(Gesture::Tapped(position)) => {
                // A mouse clicks where it is released, a finger where it
                // lifts.
                let inside = if press.is_touch() {
                    trigger.bounds().contains(position)
                } else {
                    over_trigger
                };

                state.press = None;

                if inside {
                    self.toggle(tree, trigger, renderer, shell, open);
                    shell.capture_event();
                }
            }
            Some(Gesture::Released) => state.press = None,
            Some(Gesture::Pressed(_) | Gesture::Moved(_) | Gesture::Cancelled) | None => {}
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
        let state = tree.state.downcast_ref::<State>();
        let open = self.is_open(state);
        let animating = state.presence.is_animating(Instant::now());
        let trigger = trigger_layout(layout, tree, open);

        if open {
            self.opened.draw(
                &tree.children[1],
                renderer,
                theme,
                style,
                trigger,
                cursor,
                viewport,
            );
        } else {
            self.closed.draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                trigger,
                cursor,
                viewport,
            );
        }

        let clipped = animating || state.laid_out < 1.0;

        if let Some(content) = content_layout(layout, tree).filter(|_| open || animating) {
            let draw = |renderer: &mut Renderer| {
                self.content.draw(
                    &tree.children[2],
                    renderer,
                    theme,
                    style,
                    content,
                    content_cursor(state, layout, cursor),
                    viewport,
                );
            };

            if clipped {
                // The content slides out of a growing (or shrinking) box.
                let bounds = layout.bounds();
                let clip = Rectangle {
                    y: trigger.bounds().y + trigger.bounds().height,
                    height: (bounds.y + bounds.height
                        - trigger.bounds().y
                        - trigger.bounds().height)
                        .max(0.0),
                    ..bounds
                };

                // A layer does not clip to the one it is in: clipped to the
                // viewport too, it stays inside a scroll area.
                if let Some(clip) = clip.intersection(viewport) {
                    renderer.with_layer(clip, draw);
                }
            } else {
                draw(renderer);
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let open = self.is_open(tree.state.downcast_ref::<State>());
        let trigger = trigger_layout(layout, tree, open);

        let interaction = if open {
            let trigger_interaction = self.opened.mouse_interaction(
                &tree.children[1],
                trigger,
                cursor,
                viewport,
                renderer,
            );

            let content_interaction = content_layout(layout, tree).map(|content| {
                self.content.mouse_interaction(
                    &tree.children[2],
                    content,
                    content_cursor(tree.state.downcast_ref::<State>(), layout, cursor),
                    viewport,
                    renderer,
                )
            });

            trigger_interaction.max(content_interaction.unwrap_or_default())
        } else {
            self.closed
                .mouse_interaction(&tree.children[0], trigger, cursor, viewport, renderer)
        };

        if interaction == mouse::Interaction::None
            && !self.disabled
            && cursor.is_over(trigger.bounds())
        {
            mouse::Interaction::Pointer
        } else {
            interaction
        }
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
        let open = self.open.unwrap_or(tree.state.downcast_ref::<State>().open);
        let trigger = trigger_layout(layout, tree, open);
        let content = content_layout(layout, tree);
        let [closed, opened_tree, content_tree] = &mut tree.children[..] else {
            return Vec::new();
        };

        let mut overlays = Vec::new();

        if open {
            overlays.extend(self.opened.overlay(
                opened_tree,
                trigger,
                renderer,
                viewport,
                translation,
                window,
            ));

            if let Some(content) = content {
                overlays.extend(self.content.overlay(
                    content_tree,
                    content,
                    renderer,
                    viewport,
                    translation,
                    window,
                ));
            }
        } else {
            overlays.extend(self.closed.overlay(
                closed,
                trigger,
                renderer,
                viewport,
                translation,
                window,
            ));
        }

        overlays
    }
}

impl<'a, Message, Theme, Renderer> From<Disclosure<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(widget: Disclosure<'a, Message, Theme, Renderer>) -> Self {
        widget._boxed()
    }
}

/// The layout of the trigger slot that is shown: `closed` (0) or `opened` (1).
///
/// HEAD derives a slot's layout from its stored size/translation, so the
/// slot is picked by index instead of by position in a node (see the
/// TODO(port) in `layout`).
fn trigger_layout(layout: Layout, tree: &Tree, open: bool) -> Layout {
    let index = if open { 1 } else { 0 };

    layout
        .iter(&tree.children[index..index + 1])
        .next()
        .unwrap()
        .0
}

/// The layout of the content slot (2), if it was laid out: slots that were
/// not laid out are zeroed in `layout`, which is how their absence was
/// represented by a shorter `layout::Node` before the port.
fn content_layout(layout: Layout, tree: &Tree) -> Option<Layout> {
    (tree.children[2].size != Size::ZERO)
        .then(|| layout.iter(&tree.children[2..3]).next().unwrap().0)
}

/// The cursor of the content, which is laid out at its full height while
/// it opens or closes: the part below the box is hidden, so the cursor is
/// not over it there.
fn content_cursor(state: &State, layout: Layout, cursor: mouse::Cursor) -> mouse::Cursor {
    if state.laid_out >= 1.0 || cursor.is_over(layout.bounds()) {
        cursor
    } else {
        cursor.levitate()
    }
}

/// Creates a new [`Disclosure`].
pub fn disclosure<'a, Message, Theme, Renderer>(
    closed: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    opened: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
) -> Disclosure<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    Disclosure::new(closed, opened, content)
}
