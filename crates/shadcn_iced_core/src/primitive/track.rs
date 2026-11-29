//! The sliding track of a carousel.
//!
//! [`Track`] lays all of its items out in a row (or a column), shows a
//! window of them and slides to the item at its `index` with an ease-out
//! when it changes, like [Embla Carousel](https://www.embla-carousel.com)
//! behind the carousel of shadcn/ui. The items can also be dragged (swiped)
//! with the pointer: the track follows the pointer and, once released,
//! asks to go to the item it was dragged to ([`Track::on_change`]).
//!
//! A finger swiping across the track (more up and down than along a
//! horizontal track) scrolls the page instead, like the `touch-action` Embla
//! sets; once the track follows a finger, the page around stops scrolling.
//!
//! The index lives in your state, like the value of any other control.
use super::pointer::{self, Pointer};
use crate::animation::{self, Transition};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::time::{Duration, Instant};
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, mouse, touch, window};

/// How long the track takes to slide to another item.
const SLIDE: Duration = Duration::from_millis(450);

/// How far the pointer must move before a press becomes a drag.
const DRAG_THRESHOLD: f32 = 6.0;

/// The part of an item a drag must cover to go to the next one.
const SWIPE: f32 = 0.2;

/// The sliding track of a carousel. See the [module documentation](self).
pub struct Track<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    items: Vec<Element<'a, Message, Theme, Renderer>>,
    index: usize,
    per_view: usize,
    spacing: f32,
    vertical: bool,
    height: Option<f32>,
    on_change: Option<Box<dyn Fn(usize) -> Message + 'a>>,
}

/// Creates a [`Track`] of `items`, showing the item at `index` first.
pub fn track<'a, Message, Theme, Renderer>(
    items: impl IntoIterator<Item = Element<'a, Message, Theme, Renderer>>,
    index: usize,
) -> Track<'a, Message, Theme, Renderer> {
    Track {
        items: items.into_iter().collect(),
        index,
        per_view: 1,
        spacing: 0.0,
        vertical: false,
        height: None,
        on_change: None,
    }
}

impl<'a, Message, Theme, Renderer> Track<'a, Message, Theme, Renderer> {
    /// Sets how many items are visible at once.
    pub fn per_view(mut self, count: usize) -> Self {
        self.per_view = count.max(1);
        self
    }

    /// Sets the space between items.
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Stacks the items vertically.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Gives a vertical track a fixed height: the items keep their own
    /// height and the ones that do not fit are clipped.
    pub fn height(mut self, height: Option<f32>) -> Self {
        self.height = height;
        self
    }

    /// Lets the items be dragged; `f` receives the index of the item the
    /// track was dragged to.
    pub fn on_change(mut self, f: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_change = Some(Box::new(f));
        self
    }

    /// The last index that still fills the view.
    fn last(&self) -> usize {
        self.items.len().saturating_sub(self.per_view)
    }

    /// Passes `event` to the items, with the cursor slid along with them.
    #[allow(clippy::too_many_arguments)]
    fn update_items(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        translation: Vector,
    ) where
        Renderer: iced::advanced::Renderer,
    {
        let bounds = layout.bounds();
        let cursor = match cursor.position_over(bounds) {
            Some(position) => mouse::Cursor::Available(position + translation),
            None => cursor.levitate() + translation,
        };

        // The viewport of the items, in their coordinates: the one they are
        // drawn in too.
        let visible = bounds + translation;

        for ((item, tree), layout) in self
            .items
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            item.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, &visible,
            );
        }
    }
}

#[derive(Debug, Default)]
struct State {
    /// The start of every item along the track, from the layout.
    starts: Vec<f32>,
    /// The offset of the track.
    offset: Transition,
    /// The index the offset goes to, once known.
    index: Option<usize>,
    drag: Option<Drag>,
}

#[derive(Debug, Clone, Copy)]
struct Drag {
    /// The pointer that pressed: other fingers are ignored.
    pointer: Pointer,
    origin: Point,
    offset: f32,
    dragging: bool,
}

impl State {
    fn start(&self, index: usize) -> f32 {
        self.starts.get(index).copied().unwrap_or_default()
    }

    /// The farthest the track can slide.
    fn max(&self, last: usize) -> f32 {
        self.start(last)
    }
}

/// The item a drag released at `offset` settles on, out of the items up to
/// `last` that start at `starts`: the one starting the nearest, or the
/// next one towards the drag (`moved` from the item `from`) when the drag
/// covers a part ([`SWIPE`]) of the space to it. The items of a vertical
/// track are as tall as their content.
fn settle(starts: &[f32], from: usize, last: usize, offset: f32, moved: f32) -> usize {
    let last = last.min(starts.len().saturating_sub(1));
    let from = from.min(last);
    let start = |index: usize| starts.get(index).copied().unwrap_or_default();
    let distance = |index: usize| (start(index) - offset).abs();

    let nearest = (0..=last)
        .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
        .unwrap_or(from);

    if nearest != from {
        return nearest;
    }

    let to = if moved > 0.0 {
        (from + 1).min(last)
    } else {
        from.saturating_sub(1)
    };
    let item = (start(to) - start(from)).abs().max(1.0);

    if to != from && moved.abs() >= item * SWIPE {
        to
    } else {
        from
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Track<'_, Message, Theme, Renderer>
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
        self.items.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.items);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let per_view = self.per_view as f32;

        let mut starts = Vec::with_capacity(self.items.len());
        let mut nodes = Vec::with_capacity(self.items.len());

        let size = if self.vertical {
            let item_limits =
                layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY)).width(width);

            let mut y = 0.0;
            let mut largest: f32 = 0.0;

            for (item, tree) in self.items.iter_mut().zip(&mut tree.children) {
                let node = item.as_widget_mut().layout(tree, renderer, &item_limits);
                let height = node.size().height;

                starts.push(y);
                nodes.push(node.move_to(Point::new(0.0, y)));
                largest = largest.max(height);
                y += height + self.spacing;
            }

            let height = self
                .height
                .unwrap_or(largest * per_view + self.spacing * (per_view - 1.0));

            Size::new(width, height)
        } else {
            let item = ((width - self.spacing * (per_view - 1.0)) / per_view).max(0.0);
            let item_limits =
                layout::Limits::new(Size::ZERO, Size::new(item, limits.max().height)).width(item);

            let mut height: f32 = 0.0;

            for (index, (child, tree)) in self.items.iter_mut().zip(&mut tree.children).enumerate()
            {
                let x = index as f32 * (item + self.spacing);
                let node = child.as_widget_mut().layout(tree, renderer, &item_limits);

                height = height.max(node.size().height);
                starts.push(x);
                nodes.push(node.move_to(Point::new(x, 0.0)));
            }

            Size::new(width, height)
        };

        tree.state.downcast_mut::<State>().starts = starts;

        layout::Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((item, tree), layout) in self
                .items
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                item.as_widget_mut()
                    .operate(tree, layout, renderer, operation);
            }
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
        _viewport: &Rectangle,
    ) {
        pointer::observe(event);

        let bounds = layout.bounds();
        let last = self.last();
        let index = self.index.min(last);
        let now = Instant::now();
        let vertical = self.vertical;
        let along = |vector: Vector| if vertical { vector.y } else { vector.x };

        {
            let state = tree.state.downcast_mut::<State>();
            let target = state.start(index);

            match state.index {
                // Slides to a new index (unless the drag goes on).
                Some(current) if current != index && state.drag.is_none_or(|d| !d.dragging) => {
                    state.offset.go(target, SLIDE, animation::ease_out, now);
                    state.index = Some(index);
                    shell.request_redraw();
                }
                Some(_) => {
                    // The layout changed (e.g. the window was resized).
                    if state.drag.is_none()
                        && !state.offset.is_animating(now)
                        && (state.offset.value(now) - target).abs() > 0.5
                    {
                        state.offset.set(target);
                    }
                }
                None => {
                    state.offset.set(target);
                    state.index = Some(index);
                }
            }

            if let Event::Window(window::Event::RedrawRequested(now)) = event
                && state.offset.is_animating(*now)
            {
                shell.request_redraw();
            }
        }

        let offset = tree.state.downcast_ref::<State>().offset.value(now);
        let translation = if vertical {
            Vector::new(0.0, offset)
        } else {
            Vector::new(offset, 0.0)
        };

        // Dragging.
        if self.on_change.is_some() && self.items.len() > self.per_view {
            let state = tree.state.downcast_mut::<State>();
            let max = state.max(last);

            // The pointer of the drag, on an event about it; the others are
            // ignored, so a second finger neither restarts nor ends it.
            let ours = state.drag.is_some_and(|drag| match (drag.pointer, event) {
                (Pointer::Mouse, Event::Mouse(_)) => true,
                (
                    Pointer::Finger(finger),
                    Event::Touch(
                        touch::Event::FingerMoved { id, .. }
                        | touch::Event::FingerLifted { id, .. }
                        | touch::Event::FingerLost { id, .. },
                    ),
                ) => *id == finger,
                _ => false,
            });

            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
                    if state.drag.is_none() =>
                {
                    let pointer = match event {
                        Event::Touch(touch::Event::FingerPressed { id, .. }) => {
                            Pointer::Finger(*id)
                        }
                        _ => Pointer::Mouse,
                    };

                    if let Some(position) = cursor.position_over(bounds) {
                        state.drag = Some(Drag {
                            pointer,
                            origin: position,
                            offset,
                            dragging: false,
                        });
                    }
                }
                Event::Mouse(mouse::Event::CursorMoved { .. })
                | Event::Touch(touch::Event::FingerMoved { .. })
                    if ours =>
                {
                    if let Some(drag) = &mut state.drag
                        && let Some(position) = cursor.position()
                    {
                        let delta = position - drag.origin;
                        let moved = along(delta);
                        let across = if vertical { delta.x } else { delta.y };

                        // A finger moving across the track first scrolls the
                        // page instead, like the `touch-action: pan-y` of
                        // Embla: the drag gives up.
                        if !drag.dragging
                            && matches!(drag.pointer, Pointer::Finger(_))
                            && across.abs() >= DRAG_THRESHOLD
                            && across.abs() > moved.abs()
                        {
                            state.drag = None;
                            return self.update_items(
                                tree,
                                event,
                                layout,
                                cursor,
                                renderer,
                                clipboard,
                                shell,
                                translation,
                            );
                        }

                        if !drag.dragging && moved.abs() >= DRAG_THRESHOLD {
                            drag.dragging = true;

                            // Like the `pointercancel` of browsers once a
                            // touch pans: whatever the press started in the
                            // items (a pressed button) is cancelled.
                            let cancel = match drag.pointer {
                                Pointer::Finger(id) => {
                                    Event::Touch(touch::Event::FingerLost { id, position })
                                }
                                Pointer::Mouse => Event::Mouse(mouse::Event::CursorLeft),
                            };

                            self.update_items(
                                tree,
                                &cancel,
                                layout,
                                mouse::Cursor::Unavailable,
                                renderer,
                                clipboard,
                                shell,
                                translation,
                            );
                        }

                        let state = tree.state.downcast_mut::<State>();

                        if let Some(drag) = state.drag
                            && drag.dragging
                        {
                            let wanted = drag.offset - moved;

                            // Rubber band past both ends.
                            let offset = if wanted < 0.0 {
                                wanted * 0.3
                            } else if wanted > max {
                                max + (wanted - max) * 0.3
                            } else {
                                wanted
                            };

                            state.offset.set(offset);
                            shell.request_redraw();
                            shell.capture_event();
                            return;
                        }
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(
                    touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. },
                ) if ours => {
                    if let Some(drag) = state.drag.take()
                        && drag.dragging
                    {
                        let moved = offset - drag.offset;
                        let from = state.index.unwrap_or(index);
                        let next = settle(&state.starts, from, last, offset, moved);

                        // Slides from where the drag left it; back to the
                        // current item if the index does not change.
                        state.offset.set(offset);
                        state
                            .offset
                            .go(state.start(next), SLIDE, animation::ease_out, now);
                        state.index = Some(next);
                        shell.request_redraw();

                        if next != from
                            && let Some(on_change) = &self.on_change
                        {
                            shell.publish(on_change(next));
                        }

                        shell.capture_event();
                        return;
                    }
                }
                _ => {}
            }
        }

        self.update_items(
            tree,
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            translation,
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
        let offset = state.offset.value(Instant::now());
        let translation = if self.vertical {
            Vector::new(0.0, offset)
        } else {
            Vector::new(offset, 0.0)
        };

        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };

        let cursor = match cursor.position_over(bounds) {
            Some(position) => mouse::Cursor::Available(position + translation),
            None => cursor.levitate() + translation,
        };

        renderer.with_layer(clip, |renderer| {
            renderer.with_translation(-translation, |renderer| {
                let visible = bounds + translation;

                for ((item, tree), layout) in
                    self.items.iter().zip(&tree.children).zip(layout.children())
                {
                    if layout.bounds().intersects(&visible.expand(1.0)) {
                        item.as_widget()
                            .draw(tree, renderer, theme, style, layout, cursor, &visible);
                    }
                }
            });
        });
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

        if state.drag.is_some_and(|drag| drag.dragging) {
            return mouse::Interaction::Grabbing;
        }

        let bounds = layout.bounds();
        let offset = state.offset.value(Instant::now());
        let translation = if self.vertical {
            Vector::new(0.0, offset)
        } else {
            Vector::new(offset, 0.0)
        };

        let Some(position) = cursor.position_over(bounds) else {
            return mouse::Interaction::None;
        };

        let cursor = mouse::Cursor::Available(position + translation);

        self.items
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((item, tree), layout)| {
                item.as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let offset = tree
            .state
            .downcast_ref::<State>()
            .offset
            .value(Instant::now());
        let slide = if self.vertical {
            Vector::new(0.0, -offset)
        } else {
            Vector::new(-offset, 0.0)
        };

        overlay::from_children(
            &mut self.items,
            tree,
            layout,
            renderer,
            viewport,
            translation + slide,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<Track<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(track: Track<'a, Message, Theme, Renderer>) -> Self {
        Element::new(track)
    }
}

#[cfg(test)]
mod tests {
    use super::{SWIPE, settle};

    use proptest::prelude::*;

    #[test]
    fn a_drag_settles_on_the_nearest_item_of_its_own_height() {
        // A vertical track of items of 400, 50, 50 and 50px.
        let starts = [0.0, 400.0, 450.0, 500.0];

        // From the second item, dragged by 120px: past the third one.
        assert_eq!(settle(&starts, 1, 3, 520.0, 120.0), 3);
        // By 40px: most of the way to the third one.
        assert_eq!(settle(&starts, 1, 3, 440.0, 40.0), 2);
        // By 5px: not enough of a swipe.
        assert_eq!(settle(&starts, 1, 3, 405.0, 5.0), 1);
        // Back by 100px: a part of the first item is enough.
        assert_eq!(settle(&starts, 1, 3, 300.0, -100.0), 0);
        // Not past the last item that can be shown.
        assert_eq!(settle(&starts, 1, 2, 520.0, 120.0), 2);
        assert_eq!(settle(&[], 3, 5, 10.0, 10.0), 0);
    }

    proptest! {
        // With items of the same size, it moves by the items the drag
        // covers, rounded, and by one for a swipe.
        #[test]
        fn items_of_the_same_size_settle_by_the_rounded_items(
            count in 1usize..12,
            size in 10.0f32..500.0,
            from in 0usize..12,
            moved in -6000.0f32..6000.0,
        ) {
            let starts: Vec<f32> = (0..count).map(|i| i as f32 * size).collect();
            let last = count - 1;
            let from = from.min(last);
            let offset = starts[from] + moved;

            let steps = (moved / size).round() as isize;
            let steps = if steps == 0 && moved.abs() >= size * SWIPE {
                moved.signum() as isize
            } else {
                steps
            };
            let expected = (from as isize + steps).clamp(0, last as isize) as usize;

            // Away from the halfway points, where rounding is a tie.
            let fraction = (moved / size).abs().fract();
            prop_assume!((fraction - 0.5).abs() > 1e-3);

            prop_assert_eq!(settle(&starts, from, last, offset, moved), expected);
        }
    }
}
