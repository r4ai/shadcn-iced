//! A widget that lays out an example at its natural height.
//!
//! A preview starts smaller than many examples (e.g. a table), and grows to
//! fit the height it measures. Laid out within the window, an example would
//! shrink to it and never measure taller: [`Natural`] lays it out without the
//! height of the window first.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Meta, Operation, Tree, Widget};
use iced::advanced::{Shell, overlay};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

/// Lays out `content` at its natural height when it is taller than the
/// limits, and within them otherwise (e.g. when it fills its height).
pub fn natural<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Natural<'a, Message, Theme, Renderer> {
    Natural {
        content: content.into(),
    }
}

pub struct Natural<'a, Message, Theme, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
}

impl<Message, Theme, Renderer> Meta for Natural<'_, Message, Theme, Renderer> {}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Natural<'_, Message, Theme, Renderer>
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
        let max = limits.max;
        let unbounded = layout::Limits::new(limits.min, Size::new(max.width, f32::INFINITY));

        self.content
            .layout(&mut tree.children[0], renderer, &unbounded);

        // An example that fills its height has no natural height.
        let height = tree.children[0].size.height;
        if !(height.is_finite() && height > max.height) {
            self.content.layout(&mut tree.children[0], renderer, limits);
        }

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

impl<'a, Message, Theme, Renderer> From<Natural<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(natural: Natural<'a, Message, Theme, Renderer>) -> Self {
        natural._boxed()
    }
}
