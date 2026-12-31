//! Displays content within a desired ratio.
//!
//! Port of <https://ui.shadcn.com/docs/components/aspect-ratio>.
use shadcn_iced_core::Element;

use iced::Renderer;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Meta, Operation, Tree, Widget};
use iced::advanced::{Shell, overlay};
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
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
) -> AspectRatio<'a, Message> {
    AspectRatio {
        content: content._boxed(),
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

impl<Message> Meta for AspectRatio<'_, Message> {}

impl<Message> Widget<Message, Theme, iced::Renderer> for AspectRatio<'_, Message> {
    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) {
        let limits_width = limits.width(self.width);
        let width = fit(limits_width.max.width, limits_width.max.height, self.ratio);
        let height = width / self.ratio;
        let size = limits.resolve(
            Length::Fixed(width),
            Length::Fixed(height),
            Size::new(width, height),
        );

        self.content.layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, size)
                .width(size.width)
                .height(size.height),
        );

        tree.size = size;
        tree.children[0].translation = Vector::ZERO;
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let (layout, tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content
            .operate(tree, layout, viewport, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let (layout, tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content
            .update(tree, event, layout, cursor, renderer, shell, viewport);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (layout, tree) = layout.iter(&tree.children).next().unwrap();

        self.content
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let (layout, tree) = layout.iter(&tree.children).next().unwrap();

        self.content
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let (layout, tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}

impl<'a, Message: 'a> From<AspectRatio<'a, Message>> for Element<'a, Message> {
    fn from(aspect_ratio: AspectRatio<'a, Message>) -> Self {
        aspect_ratio._boxed()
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
