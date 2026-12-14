//! Dashed borders (`border border-dashed`), which iced quads cannot draw.
//!
//! ```no_run
//! # use iced::advanced::Widget as _;
//! use shadcn_iced_core::primitive::dashed_border;
//! use shadcn_iced_core::tokens;
//! # fn view<'a, Message: 'a>(content: iced::Element<'a, Message>) -> iced::Element<'a, Message> {
//! // `rounded-xl border border-dashed`
//! dashed_border(content, |theme| {
//!     let t = tokens(theme);
//!     (t.palette.border, t.radius_xl())
//! })
//! ._boxed()
//! # }
//! ```
use iced::Renderer;
use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Meta, Operation, Tree, Widget};
use iced::advanced::{Shell, overlay};
use iced::widget::canvas::{self, Frame, Path, Stroke};
use iced::{Color, Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse};

/// The dashes of a 1px dashed border, as browsers draw them: 3px dashes
/// with 2px gaps.
pub const DASHES: &[f32] = &[3.0, 2.0];

/// Draws a 1px dashed border of the given color and corner radius just
/// inside `bounds`.
pub fn draw(renderer: &mut iced::Renderer, bounds: Rectangle, color: Color, radius: f32) {
    renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
        let mut frame = Frame::new(renderer, bounds.size());

        // Centered on the 1px border.
        frame.stroke(
            &Path::rounded_rectangle(
                Point::new(0.5, 0.5),
                Size::new(bounds.width - 1.0, bounds.height - 1.0),
                ((radius - 0.5).max(0.0)).into(),
            ),
            Stroke {
                line_dash: canvas::LineDash {
                    segments: DASHES,
                    offset: 0,
                },
                ..Stroke::default().with_color(color).with_width(1.0)
            },
        );

        renderer.draw_geometry(frame.into_geometry());
    });
}

/// Content with a dashed border drawn over its edge. See [`dashed_border`].
pub struct DashedBorder<'a, Message> {
    content: Element<'a, Message>,
    style: Box<dyn Fn(&Theme) -> (Color, f32) + 'a>,
}

/// Draws a 1px dashed border over the edge of `content`, with the color and
/// the corner radius given by `style`. The content keeps no border of its
/// own (or a transparent one) to make room for it.
pub fn dashed_border<'a, Message: 'a>(
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    style: impl Fn(&Theme) -> (Color, f32) + 'a,
) -> DashedBorder<'a, Message> {
    DashedBorder {
        content: content._boxed(),
        style: Box::new(style),
    }
}

impl<Message> Meta for DashedBorder<'_, Message> {
    fn is_void(&self) -> bool {
        self.content.is_void()
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for DashedBorder<'_, Message> {
    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        self.content.tag()
    }

    fn state(&self) -> iced::advanced::widget::tree::State {
        self.content.state()
    }

    fn diff(&mut self, tree: &mut Tree) {
        self.content.diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) {
        self.content.layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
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
        self.content
            .draw(tree, renderer, theme, style, layout, cursor, viewport);

        let (color, radius) = (self.style)(theme);
        draw(renderer, layout.bounds(), color, radius);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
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
        self.content
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}

impl<'a, Message: 'a> From<DashedBorder<'a, Message>> for Element<'a, Message> {
    fn from(border: DashedBorder<'a, Message>) -> Self {
        border._boxed()
    }
}
