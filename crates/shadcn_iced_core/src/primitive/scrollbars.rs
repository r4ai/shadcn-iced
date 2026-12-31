//! Scrollbars drawn over a scrollable, like the ones of Base UI's scroll
//! area.
//!
//! iced draws the scrollbars of a [`Scrollable`] in the whole height (or
//! width) of its bounds and maps the drag of the thumb onto that length.
//! Base UI insets the track by its padding (`p-px`), gives the thumb a
//! minimum size of 16px, and scrolls by the distance the pointer moved over
//! the free length of the track. [`Scrollbars`] does the same: hide the
//! scrollbars of the scrollable ([`Scrollbar::hidden`]) and wrap it, and
//! [`Scrollbars`] draws the thumbs, drags them, and jumps to where the track
//! is pressed. A finger drags the thumbs too, like the pointer events of
//! Base UI: the drag follows the finger that pressed, and the other fingers
//! do nothing until it lifts.
//!
//! ```no_run
//! # use iced::advanced::Widget as _;
//! # use shadcn_iced_core::primitive::scrollbars;
//! # use iced::widget::{scrollable, text};
//! # use iced::widget::scrollable::{Direction, Scrollbar};
//! # fn view<'a, Message: 'a>() -> iced::Element<'a, Message> {
//! let list = scrollable(text("A long text..."))
//!     .direction(Direction::Vertical(Scrollbar::hidden()));
//!
//! scrollbars(list)
//!     .vertical(true)
//!     .thumb(|_theme| iced::Color::BLACK.into())
//!     ._boxed()
//! # }
//! ```
//!
//! [`Scrollable`]: iced::widget::Scrollable
//! [`Scrollbar::hidden`]: iced::widget::scrollable::Scrollbar::hidden
use super::pointer::{self, Pointer};
use crate::math;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::shell::{Bus, Invalidation};
use iced::advanced::widget::{Id, Operation, Tree, Widget, operation, tree};
use iced::advanced::{Shell, overlay};
use iced::time::Instant;
use iced::widget::scrollable::AbsoluteOffset;
use iced::{
    Background, Element, Event, Length, Point, Rectangle, Size, Vector, border, mouse, touch,
    window,
};

/// The smallest length of a thumb (`MIN_THUMB_SIZE` of Base UI).
pub const MIN_THUMB: f32 = 16.0;

/// Scrollbars over a scrollable. See the [module documentation](self).
pub struct Scrollbars<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    vertical: bool,
    horizontal: bool,
    size: f32,
    padding: f32,
    border: f32,
    thumb: Box<dyn Fn(&Theme) -> Background + 'a>,
}

/// Creates [`Scrollbars`] over `content`, which is the scrollable.
pub fn scrollbars<'a, Message, Theme, Renderer>(
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
) -> Scrollbars<'a, Message, Theme, Renderer> {
    Scrollbars {
        content: content._boxed(),
        vertical: false,
        horizontal: false,
        size: 10.0,
        padding: 1.0,
        border: 1.0,
        thumb: Box::new(|_| Background::Color(iced::Color::BLACK)),
    }
}

impl<'a, Message, Theme, Renderer> Scrollbars<'a, Message, Theme, Renderer> {
    /// Shows a vertical scrollbar when the content is taller than the
    /// scrollable.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Shows a horizontal scrollbar when the content is wider than the
    /// scrollable.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    /// Sets the thickness of a track. Defaults to `10.0` (`w-2.5`).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Sets the padding of a track. Defaults to `1.0` (`p-px`).
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// Sets the transparent border on the inner side of a track. Defaults
    /// to `1.0` (`border-l border-l-transparent`).
    pub fn border(mut self, border: f32) -> Self {
        self.border = border;
        self
    }

    /// Sets the background of the thumbs.
    pub fn thumb(mut self, thumb: impl Fn(&Theme) -> Background + 'a) -> Self {
        self.thumb = Box::new(thumb);
        self
    }
}

/// An axis of scrolling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Axis {
    Vertical,
    Horizontal,
}

impl Axis {
    fn of(self, point: Point) -> f32 {
        match self {
            Axis::Vertical => point.y,
            Axis::Horizontal => point.x,
        }
    }

    fn offset(self, scroll: f32) -> AbsoluteOffset<Option<f32>> {
        match self {
            Axis::Vertical => AbsoluteOffset {
                x: None,
                y: Some(scroll),
            },
            Axis::Horizontal => AbsoluteOffset {
                x: Some(scroll),
                y: None,
            },
        }
    }
}

/// What [`Scrollbars`] knows of its scrollable.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Metrics {
    bounds: Size,
    content: Size,
    translation: Vector,
}

/// A drag of a thumb.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Drag {
    /// The pointer that pressed the scrollbar.
    pointer: Pointer,
    axis: Axis,
    /// Where the pointer pressed, along the axis, in the coordinates of the
    /// cursor (translated by the scrollables around).
    start: f32,
    scroll: f32,
    /// How far the positions of `CursorMoved` (in the window) are from the
    /// cursor, once known: the cursor is unavailable out of a scrollable
    /// around, where the positions still move the thumb.
    shift: Option<f32>,
}

#[derive(Debug, Clone, Copy, Default)]
struct State {
    metrics: Option<Metrics>,
    drag: Option<Drag>,
}

/// A visible scrollbar.
#[derive(Debug, Clone, Copy)]
struct Bar {
    axis: Axis,
    track: Rectangle,
    thumb: Rectangle,
    /// How far the thumb moves, for the pointer: Base UI measures the
    /// thumb with `offsetHeight`, which rounds it to a whole pixel.
    travel: f32,
    /// How far the content scrolls.
    range: f32,
    scroll: f32,
}

impl Bar {
    /// The scroll for a thumb moved by `delta` from `scroll`.
    fn scroll(&self, scroll: f32, delta: f32) -> f32 {
        math::scroll_by(scroll, delta, self.travel, self.range)
    }
}

impl<'a, Message, Theme, Renderer> Scrollbars<'a, Message, Theme, Renderer> {
    fn bars(&self, bounds: Rectangle, metrics: Metrics) -> [Option<Bar>; 2] {
        let Metrics {
            bounds: viewport,
            content,
            translation,
        } = metrics;

        let vertical = self.vertical && content.height > viewport.height;
        let horizontal = self.horizontal && content.width > viewport.width;

        // Where both are shown, each track stops at the corner.
        let corner = |other: bool| if other { self.size } else { 0.0 };
        let padding = self.padding;

        let bar = |length: f32, viewport: f32, content: f32, scroll: f32| {
            let thumb = math::thumb(length, viewport, content, scroll, padding, MIN_THUMB);

            (thumb.size, thumb.travel, thumb.range, thumb.offset)
        };

        let y = vertical.then(|| {
            let length = bounds.height - corner(horizontal);
            let (thumb, travel, range, offset) =
                bar(length, viewport.height, content.height, translation.y);
            let track = Rectangle {
                x: bounds.x + bounds.width - self.size,
                y: bounds.y,
                width: self.size,
                height: length,
            };

            Bar {
                axis: Axis::Vertical,
                track,
                thumb: Rectangle {
                    x: track.x + self.border + padding,
                    y: track.y + offset,
                    width: self.size - self.border - padding * 2.0,
                    height: thumb,
                },
                travel,
                range,
                scroll: translation.y,
            }
        });

        let x = horizontal.then(|| {
            let length = bounds.width - corner(vertical);
            let (thumb, travel, range, offset) =
                bar(length, viewport.width, content.width, translation.x);
            let track = Rectangle {
                x: bounds.x,
                y: bounds.y + bounds.height - self.size,
                width: length,
                height: self.size,
            };

            Bar {
                axis: Axis::Horizontal,
                track,
                thumb: Rectangle {
                    x: track.x + offset,
                    y: track.y + self.border + padding,
                    width: thumb,
                    height: self.size - self.border - padding * 2.0,
                },
                travel,
                range,
                scroll: translation.x,
            }
        });

        [y, x]
    }

    /// Reads the bounds, the content bounds and the translation of the
    /// scrollable.
    ///
    /// HEAD's `operate` needs a viewport and this helper has none to give,
    /// so the content's own bounds (`layout.bounds()`) are passed inside.
    fn refresh(&mut self, tree: &mut Tree, layout: Layout, renderer: &Renderer)
    where
        Renderer: iced::advanced::Renderer,
    {
        let mut query = Query(None);
        let viewport = layout.bounds();

        self.content.operate(
            &mut tree.children[0],
            layout,
            &viewport,
            renderer,
            &mut query,
        );

        tree.state.downcast_mut::<State>().metrics = query.0;
    }

    fn scroll_to(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        offset: AbsoluteOffset<Option<f32>>,
    ) where
        Renderer: iced::advanced::Renderer,
    {
        let viewport = layout.bounds();

        self.content.operate(
            &mut tree.children[0],
            layout,
            &viewport,
            renderer,
            &mut ScrollTo(Some(offset)),
        );

        // HEAD's scrollable only materializes its translation on a
        // redraw: refresh it, so the metrics below read the new offset.
        let mut bus = Bus::new();
        let mut inner = shell.local(&mut bus);
        self.content.update(
            &mut tree.children[0],
            &Event::Window(window::Event::RedrawRequested(Instant::now())),
            layout,
            cursor,
            renderer,
            &mut inner,
            &viewport,
        );
        let redraw = inner.redraw_request();
        let invalidation = inner.invalidation();
        shell.request_input_method(inner.input_method());
        shell.clipboard_mut().merge(inner.clipboard_mut());
        drop(inner);

        for (message, receipt) in bus.drain() {
            shell.forward(message, receipt);
        }

        match invalidation {
            Invalidation::None => {}
            Invalidation::Overlay => shell.invalidate_overlay(),
            Invalidation::Layout(diff) => shell.invalidate_layout_with(diff),
            Invalidation::Widgets => shell.invalidate_widgets(),
        }

        match redraw {
            window::RedrawRequest::NextFrame => shell.request_redraw(),
            window::RedrawRequest::At(at) => shell.request_redraw_at(at),
            window::RedrawRequest::Wait => {}
        }

        self.refresh(tree, layout, renderer);
    }
}

/// Reads the metrics of the first scrollable.
struct Query(Option<Metrics>);

impl Operation for Query {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if self.0.is_none() {
            operate(self);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Size,
        translation: Vector,
        _state: &mut dyn operation::Scrollable,
    ) {
        if self.0.is_none() {
            self.0 = Some(Metrics {
                bounds: bounds.size(),
                content,
                translation,
            });
        }
    }
}

/// Scrolls the first scrollable.
struct ScrollTo(Option<AbsoluteOffset<Option<f32>>>);

impl Operation for ScrollTo {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if self.0.is_some() {
            operate(self);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Size,
        _translation: Vector,
        state: &mut dyn operation::Scrollable,
    ) {
        if let Some(offset) = self.0.take() {
            // TODO(port): `Instant` preserves the pre-port immediate scroll
            // (HEAD would smooth-scroll with `Auto`); a thumb drag must
            // follow the pointer without lag.
            state.scroll_to(offset, operation::Animation::Instant, bounds, content);
        }
    }
}

impl<'a, Message, Theme, Renderer> iced::advanced::widget::Meta
    for Scrollbars<'a, Message, Theme, Renderer>
{
}
impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Scrollbars<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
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
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.content.layout(&mut tree.children[0], renderer, limits);
        tree.size = tree.children[0].size;
        tree.children[0].translation = Vector::ZERO;

        self.refresh(tree, Layout::new(tree.children[0].size), renderer);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let (child_layout, child_tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content
            .operate(child_tree, child_layout, viewport, renderer, operation);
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
        let content = layout.iter(&tree.children).next().unwrap().0;
        let state = *tree.state.downcast_ref::<State>();
        let bars = state
            .metrics
            .map(|metrics| self.bars(layout.bounds(), metrics))
            .unwrap_or_default();
        let bar = |axis: Axis| bars.into_iter().flatten().find(|bar| bar.axis == axis);

        pointer::observe(event);

        // The pointer of the drag, and where it moved to, on an event about
        // it. The cursor follows the fingers, and is translated by the
        // scrollables around, unlike the positions of touch events.
        let moved = state.drag.and_then(|drag| match (drag.pointer, event) {
            (Pointer::Mouse, Event::Mouse(mouse::Event::CursorMoved { position })) => {
                let raw = drag.axis.of(*position);
                let shift = cursor
                    .position()
                    .map(|cursor| raw - drag.axis.of(cursor))
                    .or(drag.shift);

                Some((Drag { shift, ..drag }, raw - shift.unwrap_or(0.0)))
            }
            (Pointer::Finger(finger), Event::Touch(touch::Event::FingerMoved { id, .. }))
                if *id == finger =>
            {
                Some((drag, drag.axis.of(cursor.position()?)))
            }
            _ => None,
        });

        let released = state.drag.is_some_and(|drag| match (drag.pointer, event) {
            (Pointer::Mouse, Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))) => {
                true
            }
            (
                Pointer::Finger(finger),
                Event::Touch(
                    touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
                ),
            ) => *id == finger,
            _ => false,
        });

        let pressed_by = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => Some(Pointer::Mouse),
            Event::Touch(touch::Event::FingerPressed { id, .. }) if state.drag.is_none() => {
                Some(Pointer::Finger(*id))
            }
            _ => None,
        };

        if let Some((drag, at)) = moved {
            tree.state.downcast_mut::<State>().drag = Some(drag);

            if let Some(bar) = bar(drag.axis) {
                let scroll = bar.scroll(drag.scroll, at - drag.start);

                if scroll != bar.scroll {
                    self.scroll_to(
                        tree,
                        content,
                        cursor,
                        renderer,
                        shell,
                        drag.axis.offset(scroll),
                    );
                    shell.request_redraw();
                }
            }

            shell.capture_event();

            return;
        }

        if released {
            tree.state.downcast_mut::<State>().drag = None;
        } else if matches!(
            state.drag,
            Some(Drag {
                pointer: Pointer::Finger(_),
                ..
            })
        ) && matches!(event, Event::Touch(_))
        {
            // The other fingers do not scroll while a thumb is dragged.
            shell.capture_event();

            return;
        }

        let pressed = pressed_by
            .zip(cursor.position())
            .and_then(|(pointer, position)| {
                bars.into_iter()
                    .flatten()
                    .find(|bar| bar.track.contains(position))
                    .map(|bar| (pointer, bar, position))
            });

        if let Some((pointer, bar, position)) = pressed {
            let axis = bar.axis;
            let at = axis.of(position);

            // A press on the track (not on the thumb) first moves the center
            // of the thumb under the pointer.
            // A track without room for its thumb to move does not scroll
            // (`maxThumbOffset <= 0` in Base UI).
            let scroll = if bar.thumb.contains(position) || bar.travel <= 0.0 {
                bar.scroll
            } else {
                let (start, length) = match axis {
                    Axis::Vertical => (bar.track.y, bar.thumb.height),
                    Axis::Horizontal => (bar.track.x, bar.thumb.width),
                };
                // The thumb is `padding` from the start of its track.
                let click = at - start - length / 2.0 - self.padding;
                let scroll = bar.scroll(0.0, click);

                self.scroll_to(tree, content, cursor, renderer, shell, axis.offset(scroll));

                scroll
            };

            tree.state.downcast_mut::<State>().drag = Some(Drag {
                pointer,
                axis,
                start: at,
                scroll,
                shift: None,
            });

            shell.capture_event();
            shell.request_redraw();

            return;
        }

        self.content.update(
            &mut tree.children[0],
            event,
            content,
            cursor,
            renderer,
            shell,
            viewport,
        );

        let before = tree.state.downcast_ref::<State>().metrics;
        self.refresh(tree, content, renderer);

        if tree.state.downcast_ref::<State>().metrics != before {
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
        let (child_layout, child_tree) = layout.iter(&tree.children).next().unwrap();

        self.content.draw(
            child_tree,
            renderer,
            theme,
            style,
            child_layout,
            cursor,
            viewport,
        );

        let Some(metrics) = tree.state.downcast_ref::<State>().metrics else {
            return;
        };

        let background = (self.thumb)(theme);

        for bar in self.bars(layout.bounds(), metrics).into_iter().flatten() {
            let thickness = bar.thumb.width.min(bar.thumb.height);

            renderer.fill_quad(
                renderer::Quad {
                    bounds: bar.thumb,
                    border: border::rounded(thickness / 2.0),
                    ..renderer::Quad::default()
                },
                background,
            );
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
        let state = tree.state.downcast_ref::<State>();
        let over_track = state.metrics.is_some_and(|metrics| {
            cursor.position().is_some_and(|position| {
                self.bars(layout.bounds(), metrics)
                    .into_iter()
                    .flatten()
                    .any(|bar| bar.track.contains(position))
            })
        });

        if state.drag.is_some() || over_track {
            return mouse::Interaction::Idle;
        }

        let (child_layout, child_tree) = layout.iter(&tree.children).next().unwrap();

        self.content
            .mouse_interaction(child_tree, child_layout, cursor, viewport, renderer)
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
        let (child_layout, child_tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content.overlay(
            child_tree,
            child_layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<Scrollbars<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(scrollbars: Scrollbars<'a, Message, Theme, Renderer>) -> Self {
        scrollbars._boxed()
    }
}

// The null renderer of iced (`()`) is only built with debug assertions.
#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    use iced::widget::scrollable::{Direction, Scrollbar};
    use iced::widget::{Space, scrollable};

    type Bars = Scrollbars<'static, (), iced::Theme, ()>;

    /// Scrollbars of 200px (`p-px`) over a content of 1000px.
    fn bars() -> (Bars, Tree) {
        let list = scrollable(Space::new().height(1000.0))
            .height(200.0)
            .direction(Direction::Vertical(Scrollbar::hidden()));
        let mut bars: Bars = scrollbars(list).vertical(true).padding(1.0);
        let mut tree = Tree::new(&bars);
        // HEAD's `Tree::new` does not diff: build the subtree first.
        bars.diff(&mut tree);
        let limits = layout::Limits::new(Size::ZERO, Size::new(100.0, 200.0));
        bars.layout(&mut tree, &(), &limits);

        (bars, tree)
    }

    fn send(bars: &mut Bars, tree: &mut Tree, event: Event, cursor: mouse::Cursor) {
        let window = iced::window::Headless;
        let mut bus = iced::advanced::shell::Bus::<()>::new();
        let mut shell = Shell::new(&window, iced::advanced::shell::Waker::noop(), &mut bus);
        let viewport = Rectangle::with_size(Size::new(100.0, 200.0));

        bars.update(
            tree,
            &event,
            Layout::new(tree.size),
            cursor,
            &(),
            &mut shell,
            &viewport,
        );
    }

    /// The vertical bar, laid out again.
    fn bar(bars: &mut Bars, tree: &mut Tree) -> Bar {
        let limits = layout::Limits::new(Size::ZERO, Size::new(100.0, 200.0));
        bars.layout(tree, &(), &limits);
        let metrics = tree.state.downcast_ref::<State>().metrics.unwrap();

        bars.bars(Rectangle::with_size(tree.size), metrics)[0].expect("a vertical bar")
    }

    fn press() -> Event {
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
    }

    fn moved(x: f32, y: f32) -> Event {
        Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(x, y),
        })
    }

    #[test]
    fn a_press_on_the_track_centers_the_thumb_under_the_pointer() {
        let (mut bars, mut tree) = bars();
        let x = bar(&mut bars, &mut tree).track.center_x();

        let cursor = mouse::Cursor::Available(Point::new(x, 120.0));
        send(&mut bars, &mut tree, press(), cursor);

        let thumb = bar(&mut bars, &mut tree).thumb;
        assert!(
            (thumb.center_y() - 120.0).abs() < 0.5,
            "the center of the thumb is at {}",
            thumb.center_y()
        );
    }

    #[test]
    fn a_drag_in_a_scrolled_scrollable_moves_by_the_pointer() {
        let (mut bars, mut tree) = bars();
        let x = bar(&mut bars, &mut tree).track.center_x();

        // On the thumb, with the cursor translated by 300px (a scrollable
        // around, scrolled), unlike the positions of the moves.
        let cursor = |y: f32| mouse::Cursor::Available(Point::new(x, y));
        send(&mut bars, &mut tree, press(), cursor(10.0));
        let before = bar(&mut bars, &mut tree);
        assert_eq!(before.scroll, 0.0);

        send(&mut bars, &mut tree, moved(x, 320.0), cursor(20.0));
        let after = bar(&mut bars, &mut tree);
        let expected = math::scroll_by(0.0, 10.0, before.travel, before.range);
        assert!(
            (after.scroll - expected).abs() <= 1.0,
            "{} {expected}",
            after.scroll
        );

        // Out of the scrollable around, where the cursor is unavailable.
        let away = mouse::Cursor::Levitating(Point::new(x, 30.0));
        send(&mut bars, &mut tree, moved(x, 330.0), away);
        let away = bar(&mut bars, &mut tree);
        let expected = math::scroll_by(0.0, 20.0, before.travel, before.range);
        assert!(
            (away.scroll - expected).abs() <= 1.0,
            "{} {expected}",
            away.scroll
        );
    }
}
