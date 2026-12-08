//! A vertically stacked set of interactive headings that each reveal a
//! section of content.
//!
//! Port of <https://ui.shadcn.com/docs/components/accordion>.
//!
//! By default, items open and close on their own (`multiple`). Use
//! [`Accordion::single`] to only allow one open item, controlled by your
//! application.
//!
//! ```no_run
//! # use shadcn_iced::accordion::accordion;
//! # fn view<'a>() -> iced::Element<'a, ()> {
//! accordion()
//!     .item("Is it accessible?", iced::widget::text("Yes."))
//!     .item("Is it styled?", iced::widget::text("Yes."))
//!     .into()
//! # }
//! ```
use shadcn_iced_core::icon::lucide;
use shadcn_iced_core::primitive::roving::Keys;
use shadcn_iced_core::primitive::{Disclosure, Pressable, pointer, roving};
use shadcn_iced_core::theme::alpha;
use shadcn_iced_core::{Element, font, style, tokens};

use iced::advanced::Shell;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Id, Meta, Operation, Tree, Widget, tree};
use iced::widget::{Column, Row, container, space, text};
use iced::Renderer;
use iced::{Alignment, Background, Color, Event, Length, Rectangle, Size, Theme, mouse};

struct Item<'a, Message> {
    title: String,
    content: Element<'a, Message>,
    open: bool,
    disabled: bool,
}

/// An accordion. See the [module documentation](self).
pub struct Accordion<'a, Message> {
    items: Vec<Item<'a, Message>>,
    single: Option<(Option<usize>, Box<dyn Fn(Option<usize>) -> Message + 'a>)>,
    bordered: bool,
    width: Length,
}

/// Creates an empty [`Accordion`].
pub fn accordion<'a, Message: Clone + 'a>() -> Accordion<'a, Message> {
    Accordion {
        items: Vec::new(),
        single: None,
        bordered: false,
        width: Length::Fill,
    }
}

impl<'a, Message: Clone + 'a> Accordion<'a, Message> {
    fn push(
        mut self,
        title: impl Into<String>,
        content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
        open: bool,
        disabled: bool,
    ) -> Self {
        self.items.push(Item {
            title: title.into(),
            content: content._boxed(),
            open,
            disabled,
        });
        self
    }

    /// Appends an item.
    pub fn item(self, title: impl Into<String>, content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a) -> Self {
        self.push(title, content, false, false)
    }

    /// Appends an item that starts open. A [`single`](Self::single)
    /// accordion opens the item it is given instead.
    pub fn open_item(
        self,
        title: impl Into<String>,
        content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.push(title, content, true, false)
    }

    /// Appends an item that cannot be toggled. Like in shadcn/ui, it looks
    /// like the others.
    pub fn disabled_item(
        self,
        title: impl Into<String>,
        content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.push(title, content, false, true)
    }

    /// Only allows one item to be open at a time. `open` is the index of the
    /// open item.
    pub fn single(
        mut self,
        open: Option<usize>,
        on_change: impl Fn(Option<usize>) -> Message + 'a,
    ) -> Self {
        self.single = Some((open, Box::new(on_change)));
        self
    }

    /// Draws a border around the accordion and pads its items, like the
    /// "Borders" example (`rounded-lg border`, items `border-b px-4`).
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Sets the width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

/// The id of the triggers, so that the arrow keys move between them only.
fn trigger_id() -> Id {
    Id::new("shadcn-accordion-trigger")
}

/// `AccordionTrigger`: `rounded-lg py-2.5 text-left text-sm font-medium
/// hover:underline`, with a muted `size-4` chevron.
fn trigger<'a, Message: Clone + 'a>(
    title: &str,
    open: bool,
    disabled: bool,
) -> Element<'a, Message> {
    // `aria-disabled:opacity-50` never applies: Base UI disables the trigger
    // with the `disabled` attribute instead, so it looks enabled.
    let opacity = 1.0;

    let row = Row::with_children([
        text(title.to_owned())
            .size(style::text::SM)
            .font(font::medium())
            .line_height(iced::Pixels(20.0))
            .style(move |theme: &Theme| text::Style {
                color: Some(alpha(tokens(theme).palette.foreground, opacity)),
                selection: None,
            })
            ._boxed(),
        space().width(Length::Fill)._boxed(),
        (if open {
            lucide::CHEVRON_UP
        } else {
            lucide::CHEVRON_DOWN
        })
        .sized(16)
        .style(move |theme: &Theme| text::Style {
            color: Some(alpha(tokens(theme).palette.muted_foreground, opacity)),
            selection: None,
        })
        ._boxed(),
    ])
    .align_y(Alignment::Start);

    // `py-2.5`
    let row = container(row).padding([10, 0]).width(Length::Fill);

    let row: Element<'a, Message> = if disabled {
        row._boxed()
    } else {
        HoverUnderline {
            content: row._boxed(),
            underlined: std::cell::Cell::new(false),
        }
        ._boxed()
    };

    // The trigger takes the keyboard focus; the disclosure toggles on
    // Enter and Space. `rounded-lg border border-transparent`,
    // `focus-visible:border-ring focus-visible:ring-3
    // focus-visible:ring-ring/50`
    Pressable::new(row)
        .id(trigger_id())
        .disabled(disabled)
        .focusable(true)
        .width(Length::Fill)
        .padding(1)
        .interaction(mouse::Interaction::Pointer)
        .focus_style(|theme, _status, focused| {
            let t = tokens(theme);

            iced::widget::button::Style {
                border: style::border(
                    if focused {
                        t.palette.ring
                    } else {
                        Color::TRANSPARENT
                    },
                    t.radius_lg(),
                ),
                ..iced::widget::button::Style::default()
            }
        })
        .ring(|theme, _status, focused| {
            focused.then(|| {
                let t = tokens(theme);

                style::ring(&t, t.radius_lg())
            })
        })
        ._boxed()
}

impl<'a, Message: Clone + 'a> From<Accordion<'a, Message>> for Element<'a, Message> {
    fn from(accordion: Accordion<'a, Message>) -> Self {
        let count = accordion.items.len();
        let single = accordion.single;
        let bordered = accordion.bordered;

        let items = accordion
            .items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                // `text-sm`, `pt-0 pb-2.5`
                let content = container(item.content)
                    .padding(iced::Padding::ZERO.bottom(10))
                    .width(Length::Fill)
                    .style(|theme: &Theme| container::Style {
                        text_color: Some(tokens(theme).palette.foreground),
                        ..container::Style::default()
                    });

                let mut disclosure = Disclosure::new(
                    trigger(&item.title, false, item.disabled),
                    trigger(&item.title, true, item.disabled),
                    content,
                )
                .default_open(item.open)
                .disabled(item.disabled);

                if let Some((open, on_change)) = &single {
                    let is_open = *open == Some(index);
                    let message = on_change(if is_open { None } else { Some(index) });

                    disclosure = disclosure.open(is_open).on_toggle(move |_| message.clone());
                }

                let item = container(disclosure).padding(if bordered { [0, 16] } else { [0, 0] });

                // `not-last:border-b`
                if index + 1 < count {
                    Column::with_children([
                        item._boxed(),
                        super::separator::separator()._boxed(),
                    ])
                    ._boxed()
                } else {
                    item._boxed()
                }
            });

        // Like Radix's accordion, every trigger is in the Tab order, and the
        // arrow keys move between them (wrapping around), Home and End to
        // the first and the last ones, skipping the disabled ones.
        let column = roving(Column::with_children(items).width(accordion.width))
            .keys(Keys::Vertical)
            .only(trigger_id());

        if bordered {
            // The items sit inside the border.
            container(column)
                .width(accordion.width)
                .padding(1)
                .style(|theme: &Theme| {
                    let t = tokens(theme);

                    container::Style {
                        border: style::border(t.palette.border, t.radius_lg()),
                        ..container::Style::default()
                    }
                })
                ._boxed()
        } else {
            column._boxed()
        }
    }
}

/// Underlines the title of a trigger while hovered (`hover:underline`).
///
/// The content is the padded trigger row, whose first child is the title.
struct HoverUnderline<'a, Message> {
    content: Element<'a, Message>,
    /// Whether the underline was drawn, to redraw only when the cursor
    /// enters or leaves the trigger.
    underlined: std::cell::Cell<bool>,
}

impl<Message> Meta for HoverUnderline<'_, Message> {}

impl<Message> Widget<Message, Theme, iced::Renderer> for HoverUnderline<'_, Message> {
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
        pointer::observe(event);

        // A finger underlines the trigger only while it touches the screen.
        if let Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft)
        | Event::Touch(_) = event
            && pointer::is_hovered(cursor, layout.bounds()) != self.underlined.get()
        {
            shell.request_redraw();
        }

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
        use iced::advanced::Renderer as _;

        self.content
            .draw(tree, renderer, theme, style, layout, cursor, viewport);

        let underlined = pointer::is_hovered(cursor, layout.bounds());
        self.underlined.set(underlined);

        if !underlined {
            return;
        }

        // container > row > title
        let Some((row, row_tree)) = layout.iter(&tree.children).next() else {
            return;
        };
        let Some((title, _)) = row.iter(&row_tree.children).next() else {
            return;
        };

        let bounds = title.bounds();

        renderer.fill_quad(
            renderer::Quad {
                bounds: Rectangle {
                    x: bounds.x,
                    y: bounds.y + 16.5,
                    width: bounds.width,
                    height: 1.0,
                },
                ..renderer::Quad::default()
            },
            Background::Color(tokens(theme).palette.foreground),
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
        self.content
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }
}