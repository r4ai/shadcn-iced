//! A composable, themeable and customizable sidebar component.
//!
//! Port of <https://ui.shadcn.com/docs/components/sidebar>. Whether the
//! sidebar is collapsed (to icons) lives in your state:
//!
//! ```no_run
//! # use shadcn_iced::sidebar::{sidebar, group, item};
//! # use shadcn_iced_core::icon::lucide;
//! # #[derive(Clone)] enum Message { Home, Inbox }
//! # fn view<'a>(content: iced::Element<'a, Message>) -> iced::Element<'a, Message> {
//! let nav = sidebar()
//!     .group(
//!         group("Application")
//!             .item(item("Home").icon(lucide::HOUSE).active(true).on_press(Message::Home))
//!             .item(item("Inbox").icon(lucide::INBOX).badge("24").on_press(Message::Inbox)),
//!     );
//!
//! shadcn_iced::sidebar::layout(nav, content)._boxed()
//! # }
//! ```
use shadcn_iced_core::icon::{Icon, lucide};
use shadcn_iced_core::primitive::focus::Ring;
use shadcn_iced_core::primitive::{Pressable, Side, animated_width};
use shadcn_iced_core::theme::alpha;
use shadcn_iced_core::{Element, font, style, tokens};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Meta, Operation, Tree, Widget};
use iced::advanced::{Shell, overlay};
use iced::keyboard;
use iced::widget::button::{Status, Style};
use iced::widget::{Column, Row, container, space, text};
use iced::Renderer;
use iced::{Alignment, Background, Length, Theme, border, mouse};

/// The width of an expanded sidebar (`16rem`).
pub const WIDTH: f32 = 256.0;

/// The width of a sidebar collapsed to icons (`3rem`).
pub const WIDTH_ICON: f32 = 48.0;

/// The visual style of a [`Sidebar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Variant {
    /// Attached to the edge of the window, with a border.
    #[default]
    Sidebar,
    /// Detached, rounded and with a shadow.
    Floating,
    /// Like `Floating` but blending with the background; the main content
    /// is drawn as an inset card by [`layout`].
    Inset,
}

/// The size of an [`Item`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Size {
    /// `h-8 text-sm`
    #[default]
    Default,
    /// `h-7 text-xs`
    Sm,
    /// `h-12 text-sm`
    Lg,
}

impl Size {
    fn height(self) -> f32 {
        match self {
            Size::Default => 32.0,
            Size::Sm => 28.0,
            Size::Lg => 48.0,
        }
    }

    fn text_size(self) -> f32 {
        match self {
            Size::Sm => style::text::XS,
            _ => style::text::SM,
        }
    }
}

/// An item of a [`Group`] (`SidebarMenuButton`).
pub struct Item<'a, Message> {
    label: String,
    size: Size,
    content: Option<Element<'a, Message>>,
    leading: Option<Element<'a, Message>>,
    icon: Option<Icon>,
    active: bool,
    badge: Option<String>,
    on_press: Option<Message>,
    children: Vec<Item<'a, Message>>,
    action: Option<Element<'a, Message>>,
}

/// Creates a sidebar [`Item`].
pub fn item<'a, Message>(label: impl Into<String>) -> Item<'a, Message> {
    Item {
        label: label.into(),
        size: Size::Default,
        content: None,
        leading: None,
        icon: None,
        active: false,
        badge: None,
        on_press: None,
        children: Vec::new(),
        action: None,
    }
}

impl<'a, Message> Item<'a, Message> {
    /// Sets the icon.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the size (`size="sm"`, `size="lg"`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Replaces the label with arbitrary content, e.g. an avatar and two
    /// lines of text in a `size="lg"` item. The label is still used for the
    /// tooltip of a collapsed sidebar.
    pub fn content(mut self, content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a) -> Self {
        self.content = Some(content._boxed());
        self
    }

    /// Shows an arbitrary element instead of an icon, e.g. a logo or an
    /// avatar in a `size="lg"` item.
    pub fn icon_element(mut self, element: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a) -> Self {
        self.leading = Some(element._boxed());
        self
    }

    /// Marks the item as the current page.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Shows a badge on the right (`SidebarMenuBadge`).
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Sets the message produced when the item is pressed.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// Appends a nested item (`SidebarMenuSub`).
    pub fn child(mut self, item: Item<'a, Message>) -> Self {
        self.children.push(item);
        self
    }

    /// Shows an element on the right instead of a badge
    /// (`SidebarMenuAction`), e.g. a [`menu_action`] or a dropdown menu.
    pub fn action(mut self, action: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a) -> Self {
        self.action = Some(action._boxed());
        self
    }
}

/// A group of items with a label (`SidebarGroup`).
pub struct Group<'a, Message> {
    label: Option<String>,
    items: Vec<Item<'a, Message>>,
}

/// Creates a [`Group`] with a label.
pub fn group<'a, Message>(label: impl Into<String>) -> Group<'a, Message> {
    Group {
        label: Some(label.into()),
        items: Vec::new(),
    }
}

/// Creates a [`Group`] without label.
pub fn unlabeled_group<'a, Message>() -> Group<'a, Message> {
    Group {
        label: None,
        items: Vec::new(),
    }
}

impl<'a, Message> Group<'a, Message> {
    /// Appends an item.
    pub fn item(mut self, item: Item<'a, Message>) -> Self {
        self.items.push(item);
        self
    }
}

/// A sidebar. See the [module documentation](self).
pub struct Sidebar<'a, Message> {
    header: Option<Element<'a, Message>>,
    header_item: Option<Item<'a, Message>>,
    footer_item: Option<Item<'a, Message>>,
    groups: Vec<Group<'a, Message>>,
    footer: Option<Element<'a, Message>>,
    collapsed: bool,
    variant: Variant,
    side: Side,
    width: f32,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
}

/// Creates an empty [`Sidebar`].
pub fn sidebar<'a, Message: Clone + 'a>() -> Sidebar<'a, Message> {
    Sidebar {
        header: None,
        header_item: None,
        footer_item: None,
        groups: Vec::new(),
        footer: None,
        collapsed: false,
        variant: Variant::Sidebar,
        side: Side::Left,
        width: WIDTH,
        on_toggle: None,
    }
}

impl<'a, Message: Clone + 'a> Sidebar<'a, Message> {
    /// Sets the header (`SidebarHeader`).
    pub fn header(mut self, header: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a) -> Self {
        self.header = Some(header._boxed());
        self
    }

    /// Sets the header to a menu item, e.g. a team switcher, which
    /// collapses with the sidebar.
    pub fn header_item(mut self, item: Item<'a, Message>) -> Self {
        self.header_item = Some(item);
        self
    }

    /// Sets the footer to a menu item, e.g. the current user, which
    /// collapses with the sidebar.
    pub fn footer_item(mut self, item: Item<'a, Message>) -> Self {
        self.footer_item = Some(item);
        self
    }

    /// Appends a group.
    pub fn group(mut self, group: Group<'a, Message>) -> Self {
        self.groups.push(group);
        self
    }

    /// Sets the footer (`SidebarFooter`).
    pub fn footer(mut self, footer: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a) -> Self {
        self.footer = Some(footer._boxed());
        self
    }

    /// Collapses the sidebar to icons (`collapsible="icon"`); labels are
    /// shown as tooltips.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Sets the variant.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the side of the window. Only [`Side::Left`] and [`Side::Right`]
    /// are meaningful.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Sets the width when expanded.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets the message asking to collapse (`true`) or expand (`false`) the
    /// sidebar when <kbd>Ctrl</kbd>+<kbd>B</kbd> (or <kbd>⌘</kbd>+<kbd>B</kbd>)
    /// is pressed anywhere in the [`layout`] around it, like the
    /// `SIDEBAR_KEYBOARD_SHORTCUT` of shadcn/ui's `SidebarProvider`.
    pub fn on_toggle(mut self, on_toggle: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_toggle = Some(Box::new(on_toggle));
        self
    }
}

/// `ring-sidebar-ring outline-hidden focus-visible:ring-2`: a focusable
/// button of the sidebar, with its own focus ring.
fn focusable<'a, Message>(pressable: Pressable<'a, Message>) -> Pressable<'a, Message> {
    pressable.focusable(true).ring(|theme, _status, focused| {
        focused.then(|| {
            let t = tokens(theme);

            Ring {
                color: t.palette.sidebar_ring,
                width: 2.0,
                radius: t.radius_md().into(),
            }
        })
    })
}

/// The style of a menu button.
pub fn button_style(theme: &Theme, status: Status, active: bool) -> Style {
    let t = tokens(theme);
    let p = &t.palette;
    let hovered = matches!(status, Status::Hovered | Status::Pressed);

    Style {
        background: (active || hovered).then_some(Background::Color(p.sidebar_accent)),
        text_color: if active || hovered {
            p.sidebar_accent_foreground
        } else {
            p.sidebar_foreground
        },
        border: border::rounded(t.radius_md()),
        ..Style::default()
    }
}

/// `SidebarMenuBadge`: `h-5 min-w-5 rounded-md px-1 text-xs font-medium`.
fn badge<'a, Message: 'a>(badge: String, highlighted: bool) -> Element<'a, Message> {
    let narrow = badge.chars().count() < 2;
    let label = text(badge)
        .size(style::text::XS)
        .font(font::medium())
        .style(move |theme: &Theme| {
            let p = tokens(theme).palette;
            text::Style {
                color: Some(if highlighted {
                    p.sidebar_accent_foreground
                } else {
                    p.sidebar_foreground
                }),
            selection: None,
            }
        });

    let badge = container(label).center_y(20);

    if narrow {
        badge.center_x(20)._boxed()
    } else {
        badge.padding([0, 4])._boxed()
    }
}

/// A small button shown on the right of an [`Item`] (`SidebarMenuAction`,
/// `w-5 aspect-square rounded-md hover:bg-sidebar-accent`).
pub fn menu_action<'a, Message: Clone + 'a>(icon: Icon, on_press: Message) -> Element<'a, Message> {
    focusable(Pressable::new(container(icon.sized(16)).center(20)))
        .on_press(on_press)
        .style(|theme, status| {
            let t = tokens(theme);
            let p = &t.palette;
            let hovered = matches!(status, Status::Hovered | Status::Pressed);

            Style {
                background: hovered.then_some(Background::Color(p.sidebar_accent)),
                text_color: if hovered {
                    p.sidebar_accent_foreground
                } else {
                    p.sidebar_foreground
                },
                border: border::rounded(t.radius_md()),
                ..Style::default()
            }
        })
        ._boxed()
}

fn menu_button<'a, Message: Clone + 'a>(
    item: Item<'a, Message>,
    collapsed: bool,
    sub: bool,
) -> Element<'a, Message> {
    let active = item.active;
    let label = item.label.clone();
    let size = item.size;

    let trailing: Option<Element<'a, Message>> = if collapsed {
        None
    } else if let Some(action) = item.action {
        Some(action)
    } else {
        item.badge.map(|label| badge(label, active))
    };
    let has_trailing = trailing.is_some();

    // `gap-2 rounded-md p-2 text-sm`, `data-active:font-medium`
    let body: Option<Element<'a, Message>> = match item.content {
        Some(content) => (!collapsed).then_some(content),
        None => (!collapsed).then(|| {
            text(item.label)
                .size(if sub {
                    style::text::SM
                } else {
                    size.text_size()
                })
                .font(if active && !sub {
                    font::medium()
                } else {
                    font::sans()
                })
                .wrapping(text::Wrapping::None)
                .width(Length::Fill)
                ._boxed()
        }),
    };

    let mut content_children: Vec<Element<'a, Message>> = Vec::new();
    if let Some(leading) = item.leading {
        content_children.push(leading);
    }
    if let Some(icon) = item.icon {
        content_children.push(icon.sized(16)._boxed());
    }
    if let Some(body) = body {
        content_children.push(container(body).width(Length::Fill)._boxed());
    }
    if let Some(trailing) = trailing {
        content_children.push(trailing);
    }
    let content = Row::with_children(content_children)
        .spacing(8)
        .align_y(Alignment::Center);

    // `group-data-[collapsible=icon]:size-8! p-2!`, `p-0!` when `lg`
    let padding = if collapsed && size == Size::Lg {
        iced::Padding::ZERO
    } else if has_trailing && !sub {
        // The badge and the action sit at `right-1`.
        iced::Padding::from([0, 8]).right(4)
    } else {
        iced::Padding::from([0, 8])
    };

    let height = if sub {
        28.0
    } else if collapsed {
        32.0
    } else {
        size.height()
    };

    let interactive = item.on_press.is_some();
    let button = Pressable::new(container(content).center_y(Length::Fill));
    let button = if interactive {
        focusable(button)
    } else {
        button
    };

    let button: Element<'a, Message> = button
        .on_press_maybe(item.on_press)
        .width(if collapsed {
            Length::Fixed(32.0)
        } else {
            Length::Fill
        })
        .height(height)
        .padding(padding)
        .clip(true)
        .style(move |theme, status| button_style(theme, status, active))
        ._boxed();

    let button = if collapsed {
        Element::from(
            super::tooltip::tooltip(button, label)
                .side(Side::Right)
                .offset(8.0),
        )
    } else {
        button
    };

    if item.children.is_empty() || collapsed {
        return button;
    }

    // `SidebarMenuSub`: `mx-3.5 translate-x-px border-l px-2.5 py-0.5
    // gap-1`
    let children = Column::with_children(
        item.children
            .into_iter()
            .map(|child| menu_button(child, false, true)),
    )
    .spacing(4)
    .padding(iced::Padding::from([2, 10]).left(11));

    let line =
        container(space().width(1).height(Length::Fill)).style(|theme: &Theme| container::Style {
            background: Some(Background::Color(tokens(theme).palette.sidebar_border)),
            ..container::Style::default()
        });

    // The guide line spans the nested items: a `Stack` sizes itself after its
    // first layer, so the line can fill its height.
    Column::with_children(vec![
        button,
        container(iced::widget::Stack::with_children(vec![
            children._boxed(),
            line._boxed(),
        ]))
        .padding(iced::Padding::ZERO.left(15).right(13))
        ._boxed(),
    ])
    ._boxed()
}

impl<'a, Message: Clone + 'a> From<Sidebar<'a, Message>> for Element<'a, Message> {
    fn from(sidebar: Sidebar<'a, Message>) -> Self {
        let collapsed = sidebar.collapsed;

        let groups = sidebar.groups.into_iter().map(|group| {
            let label = group.label.filter(|_| !collapsed).map(|label| {
                container(
                    text(label)
                        .size(style::text::XS)
                        .font(font::medium())
                        .style(|theme: &Theme| text::Style {
                            color: Some(alpha(tokens(theme).palette.sidebar_foreground, 0.7)),
                        selection: None,
    }),
                )
                .padding([0, 8])
                .center_y(32)
            });

            let mut group_children: Vec<Element<'a, Message>> = Vec::new();
            if let Some(label) = label {
                group_children.push(label._boxed());
            }
            group_children.push(
                // `SidebarMenu`: `gap-0`
                Column::with_children(
                    group
                        .items
                        .into_iter()
                        .map(|item| menu_button(item, collapsed, false)),
                )
                ._boxed(),
            );
            Column::with_children(group_children)
                .padding(8)
                .width(Length::Fill)
                ._boxed()
        });

        // `SidebarHeader` / `SidebarFooter`: `gap-2 p-2`
        let header = sidebar.header.or_else(|| {
            sidebar
                .header_item
                .map(|item| menu_button(item, collapsed, false))
        });
        let footer = sidebar.footer.or_else(|| {
            sidebar
                .footer_item
                .map(|item| menu_button(item, collapsed, false))
        });

        let mut body_children: Vec<Element<'a, Message>> = Vec::new();
        if let Some(header) = header {
            body_children.push(
                container(header)
                    .padding(8)
                    .width(Length::Fill)
                    ._boxed(),
            );
        }
        body_children.push(
            // `SidebarContent`: `no-scrollbar gap-0`
            iced::widget::scrollable(Column::with_children(groups))
                .direction(iced::widget::scrollable::Direction::Vertical(
                    iced::widget::scrollable::Scrollbar::hidden(),
                ))
                .height(Length::Fill)
                ._boxed(),
        );
        if let Some(footer) = footer {
            body_children.push(
                container(footer)
                    .padding(8)
                    .width(Length::Fill)
                    ._boxed(),
            );
        }
        let body = Column::with_children(body_children).height(Length::Fill);

        let variant = sidebar.variant;
        // The container is `--sidebar-width` wide, border or `p-2`
        // included; collapsed floating sidebars keep their `p-2` and ring
        // (`w-[calc(var(--sidebar-width-icon)+(--spacing(4))+2px)]`).
        let width = match (variant, collapsed) {
            (Variant::Sidebar, true) => WIDTH_ICON - 1.0,
            (Variant::Sidebar, false) => sidebar.width - 1.0,
            (_, true) => WIDTH_ICON + 2.0,
            (_, false) => sidebar.width - 16.0,
        };

        let panel = container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |theme: &Theme| {
                let t = tokens(theme);
                let p = &t.palette;

                container::Style {
                    background: Some(Background::Color(p.sidebar)),
                    text_color: Some(p.sidebar_foreground),
                    border: match variant {
                        Variant::Floating => style::border(p.sidebar_border, t.radius_lg()),
                        _ => border::rounded(0),
                    },
                    shadow: if variant == Variant::Floating {
                        style::shadow_sm()
                    } else {
                        iced::Shadow::default()
                    },
                    ..container::Style::default()
                }
            });

        // `transition-[width] duration-200`
        let panel = animated_width(width, panel).height(Length::Fill);

        match variant {
            Variant::Sidebar => {
                let rule = super::separator::vertical_separator();
                let rule =
                    iced::widget::Rule::style(rule, |theme: &Theme| iced::widget::rule::Style {
                        color: tokens(theme).palette.sidebar_border,
                        radius: 0.0.into(),
                        fill_mode: iced::widget::rule::FillMode::Full,
                        snap: true,
                    });

                if sidebar.side == Side::Right {
                    Row::with_children(vec![rule._boxed(), panel._boxed()])._boxed()
                } else {
                    Row::with_children(vec![panel._boxed(), rule._boxed()])._boxed()
                }
            }
            Variant::Floating | Variant::Inset => {
                container(panel).padding(8).height(Length::Fill)._boxed()
            }
        }
    }
}

/// Lays out a sidebar next to the main content (`SidebarProvider` +
/// `SidebarInset`).
pub fn layout<'a, Message: Clone + 'a>(
    mut sidebar: Sidebar<'a, Message>,
    content: impl iced::advanced::widget::Widget<Message, Theme, Renderer> + 'a,
) -> Element<'a, Message> {
    let on_toggle = sidebar.on_toggle.take();
    let variant = sidebar.variant;
    let side = sidebar.side;
    let collapsed = sidebar.collapsed;

    let main = container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |theme: &Theme| {
            let t = tokens(theme);

            container::Style {
                background: Some(Background::Color(t.palette.background)),
                border: if variant == Variant::Inset {
                    border::rounded(t.radius_xl())
                } else {
                    border::rounded(0)
                },
                shadow: if variant == Variant::Inset {
                    style::shadow_sm()
                } else {
                    iced::Shadow::default()
                },
                ..container::Style::default()
            }
        });

    // `m-2 ml-0`, `ml-2` when collapsed
    let main: Element<'a, Message> = if variant == Variant::Inset {
        let padding = iced::Padding::new(8.0);
        let padding = match (side, collapsed) {
            (_, true) => padding,
            (Side::Right, false) => padding.right(0),
            (_, false) => padding.left(0),
        };

        container(main).padding(padding)._boxed()
    } else {
        main._boxed()
    };

    let sidebar: Element<'a, Message> = Element::from(sidebar);
    let row = if side == Side::Right {
        Row::with_children(vec![main, sidebar])
    } else {
        Row::with_children(vec![sidebar, main])
    };

    let layout = container(row.height(Length::Fill)).style(move |theme: &Theme| container::Style {
        background: (variant != Variant::Sidebar)
            .then(|| Background::Color(tokens(theme).palette.sidebar)),
        ..container::Style::default()
    });

    match on_toggle {
        Some(on_toggle) => Shortcut {
            content: layout._boxed(),
            on_toggle: Box::new(move || on_toggle(!collapsed)),
        }
        ._boxed(),
        None => layout._boxed(),
    }
}

/// `SIDEBAR_KEYBOARD_SHORTCUT`: <kbd>Ctrl</kbd>+<kbd>B</kbd> (or
/// <kbd>⌘</kbd>+<kbd>B</kbd>) toggles the sidebar, wherever the focus is.
struct Shortcut<'a, Message> {
    content: Element<'a, Message>,
    on_toggle: Box<dyn Fn() -> Message + 'a>,
}

impl<Message> Meta for Shortcut<'_, Message> {}

impl<Message> Widget<Message, Theme, iced::Renderer> for Shortcut<'_, Message> {
    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> iced::Size<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) {
        self.content.layout(&mut tree.children[0], renderer, limits);

        tree.size = tree.children[0].size;
        tree.children[0].translation = iced::Vector::ZERO;
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &iced::Rectangle,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .operate(&mut tree.children[0], layout, viewport, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &iced::Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &iced::Rectangle,
    ) {
        if let iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event
            && modifiers.command()
            && key.as_ref() == keyboard::Key::Character("b")
        {
            shell.publish((self.on_toggle)());
            shell.capture_event();
            return;
        }

        self.content.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &iced::Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &iced::Rectangle,
    ) {
        self.content.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &iced::Renderer,
        viewport: &iced::Rectangle,
        translation: iced::Vector,
        window: iced::Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}

/// The button that toggles the sidebar (`SidebarTrigger`).
pub fn trigger<'a, Message: Clone + 'a>(on_press: Message) -> Element<'a, Message> {
    Element::from(
        super::button::icon_button(lucide::PANEL_LEFT)
            .variant(super::button::Variant::Ghost)
            .size(super::button::Size::IconSm)
            .on_press(on_press),
    )
}