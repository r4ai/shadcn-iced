//! Styles for headings, paragraphs, lists...
//!
//! Port of <https://ui.shadcn.com/docs/components/typography>.
use shadcn_iced_core::primitive::typeset::{Typeset, typeset};
use shadcn_iced_core::{Element, font, style, tokens};

use iced::Renderer;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Meta, Operation, Tree, Widget, tree};
use iced::advanced::{Shell, overlay};
use iced::widget::{Column, Row, Text, container, text};
use iced::{Background, Event, Font, Length, Rectangle, Size, Theme, Vector, border, mouse};

fn muted(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(tokens(theme).palette.muted_foreground),
        selection: None,
    }
}

/// A heading of the given size and font, with `tracking-tight`
/// (`-0.025em`).
fn heading<'a>(content: impl text::IntoFragment<'a>, size: f32, font: Font) -> Typeset<'a> {
    typeset(content.into_fragment().into_owned())
        .size(size)
        .font(font)
        .line_height(style::text::leading(size))
        .letter_spacing(-0.025 * size)
}

/// `text-4xl font-extrabold tracking-tight`
pub fn h1<'a>(content: impl text::IntoFragment<'a>) -> Typeset<'a> {
    heading(content, style::text::XL4, font::extrabold())
}

/// `text-3xl font-semibold tracking-tight`
pub fn h2<'a>(content: impl text::IntoFragment<'a>) -> Typeset<'a> {
    heading(content, style::text::XL3, font::semibold())
}

/// A section heading as in the documentation: an [`h2`] above a bottom
/// border (`border-b pb-2`) that fills the available width.
pub fn h2_bordered<'a, Message: 'a>(content: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    Column::with_children(vec![
        h2(content)._boxed(),
        container(iced::widget::space().height(1))
            .width(Length::Fill)
            .style(|theme: &Theme| container::Style {
                background: Some(Background::Color(tokens(theme).palette.border)),
                ..container::Style::default()
            })
            ._boxed(),
    ])
    .spacing(8)
    .width(Length::Fill)
    ._boxed()
}

/// `text-2xl font-semibold tracking-tight`
pub fn h3<'a>(content: impl text::IntoFragment<'a>) -> Typeset<'a> {
    heading(content, style::text::XL2, font::semibold())
}

/// `text-xl font-semibold tracking-tight`
pub fn h4<'a>(content: impl text::IntoFragment<'a>) -> Typeset<'a> {
    heading(content, style::text::XL, font::semibold())
}

/// `leading-7`
pub fn p<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content)
        .size(style::text::BASE)
        .line_height(iced::Pixels(28.0))
}

/// `text-xl text-muted-foreground`
pub fn lead<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content)
        .size(style::text::XL)
        .line_height(style::text::leading(style::text::XL))
        .style(muted)
}

/// `text-lg font-semibold`
pub fn large<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content)
        .size(style::text::LG)
        .font(font::semibold())
        .line_height(style::text::leading(style::text::LG))
}

/// `text-sm leading-none font-medium`
pub fn small<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content)
        .size(style::text::SM)
        .font(font::medium())
        .line_height(iced::Pixels(14.0))
}

/// `text-sm text-muted-foreground`
pub fn muted_text<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content)
        .size(style::text::SM)
        .line_height(style::text::leading(style::text::SM))
        .style(muted)
}

/// Inline code: `rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm font-semibold`
pub fn inline_code<'a, Message: 'a>(content: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    container(
        text(content)
            .size(style::text::SM)
            .line_height(style::text::leading(style::text::SM))
            .font(font::weight(font::mono(), iced::font::Weight::Semibold)),
    )
    .padding([3.2, 4.8])
    .style(|theme: &Theme| container::Style {
        background: Some(Background::Color(tokens(theme).palette.muted)),
        border: border::rounded(4),
        ..container::Style::default()
    })
    ._boxed()
}

/// `border-l-2 pl-6 italic`, with the line height of the page (24px).
///
/// Geist has no italic face: unless one is loaded, the text is slanted like
/// browsers synthesize an oblique face.
pub fn blockquote<'a, Message: 'a>(content: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    Row::with_children(vec![
        container(iced::widget::space())
            .width(2)
            .height(Length::Fill)
            .style(|theme: &Theme| container::Style {
                background: Some(Background::Color(tokens(theme).palette.border)),
                ..container::Style::default()
            })
            ._boxed(),
        container(
            typeset(content.into_fragment().into_owned())
                .size(style::text::BASE)
                .line_height(style::text::leading(style::text::BASE))
                .font(font::sans())
                .italic(true),
        )
        .padding(iced::Padding::ZERO.left(24))
        ._boxed(),
    ])
    .height(Length::Shrink)
    ._boxed()
}

/// A bulleted list (`ml-6 list-disc [&>li]:mt-2`).
///
/// Like `list-style-position: outside`, the 5px discs sit in the left
/// margin, 14px before the center of the first line of their items.
pub fn list<'a, Message: 'a>(
    items: impl IntoIterator<Item = impl text::IntoFragment<'a>>,
) -> Element<'a, Message> {
    let line_height = style::text::leading(style::text::BASE);

    Column::with_children(items.into_iter().map(|item| {
        let disc = container(container(iced::widget::space().width(5).height(5)).style(
            |theme: &Theme| container::Style {
                background: Some(Background::Color(tokens(theme).palette.foreground)),
                border: border::rounded(2.5),
                ..container::Style::default()
            },
        ))
        .center_y(24);

        Row::with_children(vec![
            disc._boxed(),
            text(item)
                .size(style::text::BASE)
                .line_height(line_height)
                ._boxed(),
        ])
        .spacing(11.75)
        ._boxed()
    }))
    // `[&>li]:mt-2`, the first item included.
    .spacing(8)
    .padding(iced::Padding::ZERO.top(8).left(7.25))
    ._boxed()
}

/// Balances the lines of wrapped text (`text-balance`): lays out `content`
/// in the narrowest width that does not add lines, so that its lines have
/// similar lengths.
///
/// ```no_run
/// # use iced::advanced::Widget as _;
/// # use shadcn_iced::typography::balance;
/// # fn view<'a>() -> iced::Element<'a, ()> {
/// balance(iced::widget::text("A heading long enough to wrap"))._boxed()
/// # }
/// ```
pub fn balance<'a, Message: 'a>(
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
) -> Balance<'a, Message> {
    Balance {
        content: content._boxed(),
    }
}

/// Wrapped text with balanced lines. See [`balance`].
pub struct Balance<'a, Message> {
    content: Element<'a, Message>,
}

impl<Message> Meta for Balance<'_, Message> {}

impl<Message> Widget<Message, Theme, iced::Renderer> for Balance<'_, Message> {
    fn tag(&self) -> tree::Tag {
        self.content.tag()
    }

    fn state(&self) -> tree::State {
        self.content.state()
    }

    fn diff(&mut self, tree: &mut Tree) {
        self.content.diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) {
        // `Limits::max_width` is gone in HEAD: cap the maximum directly,
        // and stop treating it as a hint when the cap bites.
        let capped = |width: f32| {
            let mut limits = *limits;

            if width < limits.max.width {
                limits.infinite.width = false;
            }

            limits.max.width = limits.max.width.min(width).max(limits.min.width);
            limits
        };

        self.content.layout(tree, renderer, limits);
        let height = tree.size.height;

        let mut fits = tree.size.width.min(limits.max.width);
        let mut narrow = limits.min.width;

        if !fits.is_finite() {
            return;
        }

        // Content that does not wrap even at the narrowest width (a single
        // word) keeps its width: narrower, it would overflow its node.
        self.content.layout(tree, renderer, &capped(narrow));
        if tree.size.height <= height + 0.01 {
            self.content.layout(tree, renderer, limits);

            return;
        }

        // Like browsers, bisect the width while the height does not change.
        while fits - narrow > 0.5 {
            let width = (fits + narrow) / 2.0;

            self.content.layout(tree, renderer, &capped(width));

            if tree.size.height > height + 0.01 {
                narrow = width;
            } else {
                fits = width;
            }
        }

        self.content.layout(tree, renderer, &capped(fits));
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

impl<'a, Message: 'a> From<Balance<'a, Message>> for Element<'a, Message> {
    fn from(balance: Balance<'a, Message>) -> Self {
        balance._boxed()
    }
}
