//! Augments native scroll functionality for custom, cross-browser styling.
//!
//! Port of <https://ui.shadcn.com/docs/components/scroll-area>: a
//! [`Scrollable`] with thin, rounded scrollbars drawn by
//! [`Scrollbars`](shadcn_iced_core::primitive::Scrollbars), inset in their
//! track like Base UI's.
use shadcn_iced_core::primitive::{scroll_keys, scrollbars};
use shadcn_iced_core::{Element, tokens};

use iced::Renderer;
use iced::advanced::Widget as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Meta, Operation, Tree, Widget};
use iced::advanced::{Shell, overlay};
use iced::widget::Scrollable;
use iced::widget::scrollable::{
    self, Direction, Rail, Scrollbar, Scroller, Status, Style, Viewport,
};
use iced::{Background, Color, Event, Length, Rectangle, Size, Theme, Vector, border, mouse};

/// A scroll area. See the [module documentation](self).
pub struct ScrollArea<'a, Message> {
    scrollable: Scrollable<'a, Message>,
    vertical: bool,
    horizontal: bool,
}

/// Creates a vertical scroll area.
pub fn scroll_area<'a, Message: 'a>(
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
) -> ScrollArea<'a, Message> {
    ScrollArea::new(content, true, false)
}

/// Creates a horizontal scroll area.
pub fn horizontal_scroll_area<'a, Message: 'a>(
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
) -> ScrollArea<'a, Message> {
    ScrollArea::new(content, false, true)
}

/// Creates a scroll area scrolling in both directions.
pub fn both_scroll_area<'a, Message: 'a>(
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
) -> ScrollArea<'a, Message> {
    ScrollArea::new(content, true, true)
}

impl<'a, Message: 'a> ScrollArea<'a, Message> {
    fn new(
        content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
        vertical: bool,
        horizontal: bool,
    ) -> Self {
        let direction = match (vertical, horizontal) {
            (true, true) => Direction::Both {
                vertical: Scrollbar::hidden(),
                horizontal: Scrollbar::hidden(),
            },
            (false, true) => Direction::Horizontal(Scrollbar::hidden()),
            _ => Direction::Vertical(Scrollbar::hidden()),
        };

        Self {
            scrollable: Scrollable::new(unbounded(content, vertical, horizontal)._boxed())
                .direction(direction)
                .style(style),
            vertical,
            horizontal,
        }
    }

    /// Sets the width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.scrollable = self.scrollable.width(width);
        self
    }

    /// Sets the height.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.scrollable = self.scrollable.height(height);
        self
    }

    /// Sets the [`Id`](iced::widget::Id) of the scrollable, to scroll it
    /// with operations.
    pub fn id(mut self, id: impl Into<iced::widget::Id>) -> Self {
        self.scrollable = self.scrollable.id(id);
        self
    }

    /// Sets the message produced when the viewport scrolls.
    pub fn on_scroll(mut self, f: impl Fn(Viewport) -> Message + 'a) -> Self {
        self.scrollable = self.scrollable.on_scroll(move |scroll| f(scroll.viewport));
        self
    }

    /// Sets whether discrete wheel deltas animate (smooth scrolling).
    /// Defaults to iced's default (`true`); heavy full-page areas on the
    /// software renderer should pass `false` — the ease-in-out animation
    /// only looks smooth when every frame fits the refresh period.
    pub fn smooth_scroll(mut self, smooth: bool) -> Self {
        self.scrollable = self.scrollable.smooth_scroll(smooth);
        self
    }
}

impl<'a, Message: 'a> From<ScrollArea<'a, Message>> for Element<'a, Message> {
    fn from(area: ScrollArea<'a, Message>) -> Self {
        // `bg-border rounded-full` thumbs in `p-px` tracks of `w-2.5` (or
        // `h-2.5`) with a transparent `border-l` (or `border-t`).
        let scrollbars = scrollbars(area.scrollable)
            .vertical(area.vertical)
            .horizontal(area.horizontal)
            .thumb(|theme: &Theme| Background::Color(tokens(theme).palette.border));

        // A click or a tap makes it the target of the scrolling keys, like
        // a focusable scrollable `div`.
        scroll_keys(scrollbars)
            .vertical(area.vertical)
            .horizontal(area.horizontal)
            ._boxed()
    }
}

/// The scrollbar of the scroll areas that keep iced's scrollbars (select,
/// command, code block): a 7px thumb in a 10px track.
pub fn scrollbar() -> Scrollbar {
    Scrollbar::new().width(7).scroller_width(7).margin(1.5)
}

/// The style of a scroll area (`bg-border rounded-full` thumb).
pub fn style(theme: &Theme, status: Status) -> Style {
    let p = tokens(theme).palette;
    let base = scrollable::default(theme, status);

    let rail = Rail {
        background: None,
        border: border::rounded(f32::MAX),
        scroller: Scroller {
            background: Background::Color(p.border),
            border: border::rounded(f32::MAX),
        },
    };

    Style {
        container: iced::widget::container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: Some(Background::Color(Color::TRANSPARENT)),
        auto_scroll: base.auto_scroll,
    }
}

/// Lays out content unbounded along the scrolling axis.
///
/// HEAD's scrollable passes its content limits with the `infinite` flag
/// set, but flex only honors that flag on the cross axis: a shrinking
/// column's main-axis items are compressed against the finite maximum
/// instead (0.14 passed a literal infinite maximum). Laying the content
/// out with a literal infinite maximum restores the natural size the
/// scrollable expects.
pub(crate) fn unbounded<'a, Message, Theme, Renderer>(
    content: impl Widget<Message, Theme, Renderer> + 'a,
    vertical: bool,
    horizontal: bool,
) -> Unbounded<'a, Message, Theme, Renderer> {
    Unbounded {
        content: content._boxed(),
        vertical,
        horizontal,
    }
}

/// See [`unbounded`].
pub struct Unbounded<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    vertical: bool,
    horizontal: bool,
}

impl<Message, Theme, Renderer> Meta for Unbounded<'_, Message, Theme, Renderer> {}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Unbounded<'_, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        let mut max = limits.max;
        if self.vertical {
            max.height = f32::INFINITY;
        }
        if self.horizontal {
            max.width = f32::INFINITY;
        }
        let child_limits = layout::Limits::new(limits.min, max);

        self.content
            .layout(&mut tree.children[0], renderer, &child_limits);

        tree.size = tree.children[0].size;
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
        let child_layout = layout.iter(&tree.children).next().unwrap().0;
        self.content.operate(
            &mut tree.children[0],
            child_layout,
            viewport,
            renderer,
            operation,
        );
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
        let child_layout = layout.iter(&tree.children).next().unwrap().0;
        self.content.update(
            &mut tree.children[0],
            event,
            child_layout,
            cursor,
            renderer,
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
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout.iter(&tree.children).next().unwrap().0,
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
        self.content.mouse_interaction(
            &tree.children[0],
            layout.iter(&tree.children).next().unwrap().0,
            cursor,
            viewport,
            renderer,
        )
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
        let child_layout = layout.iter(&tree.children).next().unwrap().0;
        self.content.overlay(
            &mut tree.children[0],
            child_layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}
