//! A file attached to a message: an icon or a thumbnail, a name, a size and
//! actions.
//!
//! Port of <https://ui.shadcn.com/docs/components/attachment>.
//!
//! ```no_run
//! # use shadcn_iced::attachment::{attachment, State};
//! # use shadcn_iced_core::icon::lucide;
//! # fn view<'a>() -> iced::Element<'a, ()> {
//! attachment("report.pdf").icon(lucide::FILE_TEXT).description("2.4 MB").into()
//! # }
//! ```
use shadcn_iced_core::icon::{Icon, lucide};
use shadcn_iced_core::primitive::{Pressable, dashed, focus};
use shadcn_iced_core::theme::alpha;
use shadcn_iced_core::{Element, font, style, tokens};

use iced::Renderer;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Meta, Operation, Tree, Widget, tree};
use iced::advanced::{Shell, overlay};
use iced::widget::button::Status;
use iced::widget::{Column, Row, Stack, container, image, text};
use iced::{
    Alignment, Background, Border, Color, Event, Length, Padding, Rectangle, Size as Bounds, Theme,
    Vector, border, mouse, touch,
};

/// The state of an [`Attachment`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum State {
    /// Selected but not uploaded yet (`border-dashed`).
    Idle,
    /// Uploading: dimmed image.
    Uploading,
    /// Processing: dimmed image.
    Processing,
    /// Ready.
    #[default]
    Done,
    /// Failed: destructive border, media and description.
    Error,
}

/// The size of an [`Attachment`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Size {
    /// `w-10` media, `gap-2 px-2.5 py-2 text-sm`.
    #[default]
    Default,
    /// `w-8` media, `gap-2.5 px-2 py-1.5 text-xs`.
    Sm,
    /// `w-7` media, `gap-1.5 px-1.5 py-1 text-xs rounded-lg`.
    Xs,
}

impl Size {
    fn media(self) -> f32 {
        match self {
            Size::Default => 40.0,
            Size::Sm => 32.0,
            Size::Xs => 28.0,
        }
    }

    fn gap(self) -> f32 {
        match self {
            Size::Default => 8.0,
            Size::Sm => 10.0,
            Size::Xs => 6.0,
        }
    }

    /// The padding with media (`has-data-[slot=attachment-media]:p-2`,
    /// which wins), or with content only (`px-2.5 py-2`).
    fn padding(self, media: bool) -> Padding {
        match (self, media) {
            (Size::Default, false) => Padding::from([8, 10]),
            (Size::Sm, false) => Padding::from([6, 8]),
            (Size::Xs, false) => Padding::from([4, 6]),
            (Size::Default, true) => Padding::new(8.0),
            (Size::Sm, true) => Padding::new(6.0),
            (Size::Xs, true) => Padding::new(4.0),
        }
    }

    fn text_size(self) -> f32 {
        match self {
            Size::Default => style::text::SM,
            _ => style::text::XS,
        }
    }
}

enum Media {
    Icon(Icon),
    Image(image::Handle),
    Spinner,
}

/// An attachment. See the [module documentation](self).
pub struct Attachment<'a, Message> {
    title: Option<String>,
    description: Option<String>,
    media: Option<Media>,
    state: State,
    size: Size,
    vertical: bool,
    width: Option<Length>,
    actions: Vec<Element<'a, Message>>,
    on_press: Option<Message>,
}

/// Creates an [`Attachment`] with a title (usually the file name).
pub fn attachment<'a, Message: 'a>(title: impl Into<String>) -> Attachment<'a, Message> {
    let title: String = title.into();

    Attachment {
        title: (!title.is_empty()).then_some(title),
        description: None,
        media: None,
        state: State::Done,
        size: Size::Default,
        vertical: false,
        width: None,
        actions: Vec::new(),
        on_press: None,
    }
}

impl<'a, Message: Clone + 'a> Attachment<'a, Message> {
    /// Sets the description (size, type, error...).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Shows an icon as media.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.media = Some(Media::Icon(icon));
        self
    }

    /// Shows an image as media (`AttachmentMedia variant="image"`).
    pub fn image(mut self, handle: impl Into<image::Handle>) -> Self {
        self.media = Some(Media::Image(handle.into()));
        self
    }

    /// Shows a spinner as media, e.g. while uploading.
    pub fn spinner(mut self) -> Self {
        self.media = Some(Media::Spinner);
        self
    }

    /// Sets the state.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Lays the attachment out vertically, as a tile
    /// (`orientation="vertical"`).
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Sets the width, e.g. `Length::Fill` for `w-full`.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Appends an action, e.g. [`action`].
    pub fn action(
        mut self,
        action: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        self.actions.push(action._boxed());
        self
    }

    /// Makes the whole attachment pressable (`AttachmentTrigger`),
    /// highlighted on hover (`hover:bg-muted/50`).
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }
}

impl<'a, Message: Clone + 'a> From<Attachment<'a, Message>> for Element<'a, Message> {
    fn from(attachment: Attachment<'a, Message>) -> Self {
        let state = attachment.state;
        let size = attachment.size;
        let vertical = attachment.vertical;
        let has_content = attachment.title.is_some() || attachment.description.is_some();
        let padding = size.padding(attachment.media.is_some() || !has_content);

        // `w-24 has-data-[slot=attachment-content]:w-30`, border included.
        let tile_width = if has_content { 120.0 } else { 96.0 };
        let media_size = if vertical {
            tile_width - 2.0 - padding.left - padding.right
        } else {
            size.media()
        };
        let icon_size = match (vertical, size) {
            (true, _) => 24.0,
            (false, Size::Xs) => 14.0,
            (false, _) => 16.0,
        };

        let media = attachment.media.map(|media| {
            let dimmed =
                matches!(media, Media::Image(_)) && !matches!(state, State::Idle | State::Done);

            let inner: Element<'a, Message> = match media {
                Media::Icon(icon) => icon.sized(icon_size)._boxed(),
                Media::Spinner => super::spinner::spinner().size(icon_size).into(),
                Media::Image(handle) => image(handle)
                    .width(media_size)
                    .height(media_size)
                    .content_fit(iced::ContentFit::Cover)
                    // `opacity-60`
                    .opacity(if dimmed { 0.6_f32 } else { 1.0_f32 })
                    ._boxed(),
            };

            container(inner)
                .center(media_size)
                .clip(true)
                .style(move |theme: &Theme| {
                    let t = tokens(theme);
                    let p = &t.palette;
                    let error = state == State::Error;

                    container::Style {
                        background: Some(Background::Color(if error {
                            alpha(p.destructive, 0.1)
                        } else {
                            p.muted
                        })),
                        text_color: Some(if error { p.destructive } else { p.foreground }),
                        // `rounded-lg`, `rounded-md` when `xs`
                        border: border::rounded(if size == Size::Xs {
                            t.radius_md()
                        } else {
                            t.radius_lg()
                        }),
                        ..container::Style::default()
                    }
                })
        });

        // `leading-tight`, which the `text-xs` description replaces.
        let content = has_content.then(|| {
            let mut children: Vec<Element<'a, Message>> = Vec::new();
            if let Some(title) = attachment.title.clone() {
                children.push(
                    text(title)
                        .size(size.text_size())
                        .font(font::medium())
                        .wrapping(text::Wrapping::None)
                        .line_height(1.25)
                        ._boxed(),
                );
            }
            if let Some(description) = attachment.description.clone() {
                // `mt-0.5 text-xs`
                children.push(
                    text(description)
                        .size(style::text::XS)
                        .line_height(style::text::leading(style::text::XS))
                        .wrapping(text::Wrapping::None)
                        .style(move |theme: &Theme| {
                            let p = tokens(theme).palette;
                            text::Style {
                                color: Some(if state == State::Error {
                                    alpha(p.destructive, 0.8)
                                } else {
                                    p.muted_foreground
                                }),
                                selection: None,
                            }
                        })
                        ._boxed(),
                );
            }
            Column::with_children(children).spacing(2).clip(true)
        });

        let actions = (!attachment.actions.is_empty()).then(|| {
            Row::with_children(attachment.actions)
                .spacing(if vertical { 4 } else { 0 })
                .align_y(Alignment::Center)
        });

        let (body, actions): (Element<'a, Message>, _) = if vertical {
            let mut children: Vec<Element<'a, Message>> = Vec::new();
            if let Some(media) = media {
                children.push(media._boxed());
            }
            // `px-1`
            if let Some(content) = content {
                children.push(container(content).padding([0, 4])._boxed());
            }
            (
                Column::with_children(children)
                    .spacing(size.gap())
                    .width(Length::Fill)
                    ._boxed(),
                actions,
            )
        } else {
            let mut children: Vec<Element<'a, Message>> = Vec::new();
            if let Some(media) = media {
                children.push(media._boxed());
            }
            if let Some(content) = content {
                children.push(content.width(Length::Fill)._boxed());
            }
            if let Some(actions) = actions {
                children.push(actions._boxed());
            }
            (
                Row::with_children(children)
                    .spacing(size.gap())
                    .align_y(Alignment::Center)
                    ._boxed(),
                None,
            )
        };

        let width = attachment.width.unwrap_or(if vertical {
            Length::Fixed(tile_width)
        } else {
            Length::Shrink
        });

        // Inside the 1px border.
        let body = container(body)
            .padding(Padding {
                top: padding.top + 1.0,
                right: padding.right + 1.0,
                bottom: padding.bottom + 1.0,
                left: padding.left + 1.0,
            })
            .width(width);

        let pressable = attachment.on_press.is_some();

        let card: Element<'a, Message> = match attachment.on_press {
            // The trigger is a `<button>`: Tab reaches it, Enter and Space
            // press it.
            Some(message) => Pressable::new(body)
                .on_press(message)
                .focusable(true)
                .style(move |theme, status| {
                    let style = self::style(theme, state, size, status);
                    iced::widget::button::Style {
                        background: style.background,
                        text_color: style.text_color.unwrap_or_default(),
                        border: style.border,
                        ..iced::widget::button::Style::default()
                    }
                })
                .into(),
            None => body
                .style(move |theme| self::style(theme, state, size, Status::Active))
                ._boxed(),
        };

        let card = match actions {
            // `absolute top-3 right-3`, inside the border.
            Some(actions) => Stack::with_children([
                card,
                container(actions)
                    .align_right(Length::Fill)
                    .padding(Padding::new(13.0))
                    ._boxed(),
            ])
            ._boxed(),
            None => card,
        };

        if state == State::Idle || pressable {
            Outline {
                content: card,
                size,
                dashed: state == State::Idle,
                focusable: pressable,
            }
            ._boxed()
        } else {
            card
        }
    }
}

/// Draws the dashed border of an idle attachment (`border-dashed`) over
/// its content, whose own border is transparent, and the ring of a pressed
/// attachment while it holds the focus (`focus-within:ring-1
/// focus-within:ring-ring/50`).
struct Outline<'a, Message> {
    content: Element<'a, Message>,
    size: Size,
    dashed: bool,
    focusable: bool,
}

/// Whether the trigger of an attachment holds the focus.
#[derive(Debug, Clone, Copy, Default)]
struct Focus(bool);

impl<Message> Meta for Outline<'_, Message> {}

impl<Message> Widget<Message, Theme, iced::Renderer> for Outline<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Focus>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Focus::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Bounds<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) {
        self.content.layout(&mut tree.children[0], renderer, limits);

        tree.size = tree.children[0].size;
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
        let (content_layout, content_tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content.update(
            content_tree,
            event,
            content_layout,
            cursor,
            renderer,
            shell,
            viewport,
        );

        // `focus-within`: the trigger or an action holds the focus, gained
        // with a click, a tap or the keyboard. Moving the pointer never
        // moves the focus.
        if self.focusable
            && !matches!(
                event,
                Event::Mouse(
                    mouse::Event::CursorMoved { .. }
                        | mouse::Event::CursorEntered
                        | mouse::Event::CursorLeft
                        | mouse::Event::WheelScrolled { .. }
                ) | Event::Touch(touch::Event::FingerMoved { .. })
            )
        {
            let focused = focus::is_focus_within(
                &mut self.content,
                &mut tree.children[0],
                content_layout,
                renderer,
            );
            let state = tree.state.downcast_mut::<Focus>();

            if state.0 != focused {
                state.0 = focused;
                shell.request_redraw();
            }
        }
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
        let (content_layout, content_tree) = layout.iter(&tree.children).next().unwrap();

        self.content.draw(
            content_tree,
            renderer,
            theme,
            style,
            content_layout,
            cursor,
            viewport,
        );

        let bounds = layout.bounds();
        let t = tokens(theme);
        let radius = if self.size == Size::Xs {
            t.radius_lg()
        } else {
            t.radius_xl()
        };

        if tree.state.downcast_ref::<Focus>().0 {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: bounds.expand(1.0),
                    border: Border {
                        color: alpha(t.palette.ring, 0.5),
                        width: 1.0,
                        radius: (radius + 1.0).into(),
                    },
                    ..renderer::Quad::default()
                },
                Color::TRANSPARENT,
            );
        }

        if !self.dashed {
            return;
        }

        dashed::draw(renderer, bounds, t.palette.border, radius);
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
        window: Bounds,
    ) -> Vec<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let (layout, tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}

/// The style of an attachment.
pub fn style(theme: &Theme, state: State, size: Size, status: Status) -> container::Style {
    let t = tokens(theme);
    let p = &t.palette;
    let hovered = matches!(status, Status::Hovered | Status::Pressed);

    container::Style {
        // `has-[>a,>button]:hover:bg-muted/50`
        background: Some(Background::Color(if hovered {
            shadcn_iced_core::theme::over(alpha(p.muted, 0.5), p.card)
        } else {
            p.card
        })),
        text_color: Some(p.card_foreground),
        border: Border {
            color: match state {
                State::Error => alpha(p.destructive, 0.3),
                // Drawn dashed over the content.
                State::Idle => Color::TRANSPARENT,
                _ => p.border,
            },
            width: 1.0,
            // `rounded-xl`, `rounded-lg` when `xs`
            radius: border::radius(if size == Size::Xs {
                t.radius_lg()
            } else {
                t.radius_xl()
            }),
        },
        ..container::Style::default()
    }
}

/// A horizontally scrolling row of attachments (`AttachmentGroup`,
/// `gap-3 py-1`).
pub fn attachment_group<'a, Message: 'a>(
    attachments: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    iced::widget::scrollable(Row::with_children(attachments).spacing(12).padding([4, 0]))
        .direction(iced::widget::scrollable::Direction::Horizontal(
            iced::widget::scrollable::Scrollbar::hidden(),
        ))
        .width(Length::Fill)
        ._boxed()
}

/// A small ghost icon button for attachments (`AttachmentAction`,
/// `size="icon-xs"`).
pub fn action<'a, Message: Clone + 'a>(icon: Icon, on_press: Message) -> Element<'a, Message> {
    super::button::icon_button(icon)
        .variant(super::button::Variant::Ghost)
        .size(super::button::Size::IconXs)
        .on_press(on_press)
        .into()
}

/// A remove [`action`] with an `X` icon.
pub fn remove_action<'a, Message: Clone + 'a>(on_press: Message) -> Element<'a, Message> {
    action(lucide::X, on_press)
}
