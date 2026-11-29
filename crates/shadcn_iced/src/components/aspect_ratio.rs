//! Displays content within a desired ratio.
//!
//! Port of <https://ui.shadcn.com/docs/components/aspect-ratio>.
use shadcn_iced_core::Element;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::{Event, Length, Rectangle, Size, Theme, Vector, mouse};

/// Content kept at a fixed width-to-height ratio. See the
/// [module documentation](self).
pub struct AspectRatio<'a, Message> {
    content: Element<'a, Message>,
    ratio: f32,
    width: Length,
}

/// Displays `content` with the given width-to-height `ratio` (e.g.
/// `16.0 / 9.0`), filling the available width. A ratio that is not a
/// positive number (0, negative, infinite or `NaN`) makes it square.
pub fn aspect_ratio<'a, Message: 'a>(
    ratio: f32,
    content: impl Into<Element<'a, Message>>,
) -> AspectRatio<'a, Message> {
    AspectRatio {
        content: content.into(),
        ratio: if ratio > 0.0 && ratio.is_finite() {
            ratio
        } else {
            1.0
        },
        width: Length::Fill,
    }
}

impl<Message> AspectRatio<'_, Message> {
    /// Sets the width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

/// The width of the content at `ratio`: all of `width`, or as wide as
/// `height` allows where the width is unbounded (in a row, or a horizontal
/// scrollable), else nothing, rather than an infinite size.
fn fit(width: f32, height: f32, ratio: f32) -> f32 {
    if width.is_finite() {
        width
    } else if height.is_finite() {
        height * ratio
    } else {
        0.0
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for AspectRatio<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits_width = limits.width(self.width);
        let width = fit(
            limits_width.max().width,
            limits_width.max().height,
            self.ratio,
        );
        let height = width / self.ratio;
        let size = limits.resolve(
            Length::Fixed(width),
            Length::Fixed(height),
            Size::new(width, height),
        );
        let child = self.content.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, size)
                .width(size.width)
                .height(size.height),
        );

        layout::Node::with_children(size, vec![child])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.as_widget_mut().operate(
            &mut tree.children[0],
            layout.children().next().unwrap(),
            renderer,
            operation,
        );
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout.children().next().unwrap(),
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
        renderer: &mut iced::Renderer,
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
            layout.children().next().unwrap(),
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
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout.children().next().unwrap(),
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next().unwrap(),
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a> From<AspectRatio<'a, Message>> for Element<'a, Message> {
    fn from(aspect_ratio: AspectRatio<'a, Message>) -> Self {
        Element::new(aspect_ratio)
    }
}

#[cfg(test)]
mod tests {
    use super::fit;

    #[test]
    fn an_unbounded_width_is_never_infinite() {
        assert_eq!(fit(320.0, f32::INFINITY, 16.0 / 9.0), 320.0);
        assert_eq!(fit(f32::INFINITY, 90.0, 16.0 / 9.0), 160.0);
        assert_eq!(fit(f32::INFINITY, f32::INFINITY, 2.0), 0.0);
    }
}
