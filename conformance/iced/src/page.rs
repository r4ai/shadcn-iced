//! The page around every fixture: `<div class="p-4">` in the `<body>` of the
//! web runner.
//!
//! A browser page lets content taller than the viewport overflow (the
//! screenshot shows its top part), while iced lays everything out within the
//! window, which squeezes it. So the page lays its content out with an
//! unbounded height, and only falls back to the height of the viewport when
//! the content fills it (`Length::Fill`), where an unbounded height has no
//! meaning. The page itself keeps the size of the viewport, so overlays are
//! still placed within the window, like on the web.
use crate::store::Msg;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Shell, overlay};
use iced::{Element, Event, Length, Padding, Rectangle, Size, Theme, Vector, mouse};

/// The padding of the page (`p-4`).
const PADDING: f32 = 16.0;

pub struct Page<'a> {
    content: Element<'a, Msg>,
}

/// Wraps the content of a fixture in the page.
pub fn page(content: Element<'_, Msg>) -> Element<'_, Msg> {
    Page { content }._boxed()
}

impl iced::advanced::widget::Meta for Page<'_> {}

impl Widget<Msg, Theme, iced::Renderer> for Page<'_> {
    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children::<Msg, Theme, iced::Renderer>(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) {
        let size = limits.max;
        let padding = Padding::new(PADDING);
        let width = (size.width - padding.x()).max(0.0);

        let unbounded = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        self.content
            .layout(&mut tree.children[0], renderer, &unbounded);

        if !tree.children[0].size.height.is_finite() {
            let bounded = layout::Limits::new(
                Size::ZERO,
                Size::new(width, (size.height - padding.y()).max(0.0)),
            );
            self.content
                .layout(&mut tree.children[0], renderer, &bounded);
        }

        tree.size = size;
        tree.children[0].translation = Vector::new(PADDING, PADDING);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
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
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, Msg>,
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
        renderer: &mut iced::Renderer,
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
        renderer: &iced::Renderer,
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
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Msg, Theme, iced::Renderer>> {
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
