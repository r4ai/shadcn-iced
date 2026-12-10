//! Displays code or terminal output with a header, actions, line numbers
//! and highlighted lines.
//!
//! Port of <https://ui.shadcn.com/docs/components/code-block>. Copying is
//! up to you: answer the message of the copy button with
//! `iced::clipboard::write(code)`.
//!
//! ```no_run
//! # use shadcn_iced::code_block::code_block;
//! # use shadcn_iced_core::icon::lucide;
//! # #[derive(Clone)] enum Message { Copy }
//! # fn view<'a>() -> iced::Element<'a, Message> {
//! code_block("pnpm add ai")
//!     .title("Terminal")
//!     .title_icon(lucide::TERMINAL)
//!     .copy_button(Message::Copy, false)
//!     .into()
//! # }
//! ```
use super::button::{Button, Size as ButtonSize, Variant as ButtonVariant, icon_button};

use shadcn_iced_core::highlight::{self, Highlighter, Language, Token};
use shadcn_iced_core::icon::{Icon, lucide};
use shadcn_iced_core::primitive::focus::{self, FocusWithin, Ring};
use shadcn_iced_core::primitive::scroll_keys;
use shadcn_iced_core::theme::alpha;
use shadcn_iced_core::{Element, font, style, tokens};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, overlay};
use iced::widget::{Column, Row, Stack, container, scrollable, space, text};
use iced::{
    Alignment, Background, Border, Length, Padding, Pixels, Rectangle, Theme, Vector, border, mouse,
};

/// The visual style of a [`CodeBlock`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Variant {
    /// `border-input text-foreground dark:bg-input/30`
    #[default]
    Default,
    /// `border-destructive/30 text-destructive`, e.g. for errors.
    Destructive,
}

/// The size of a [`CodeBlock`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Size {
    /// `text-sm`, `px-3 py-3`
    #[default]
    Default,
    /// `text-xs`, `px-2.5 py-2.5`
    Sm,
}

impl Size {
    fn text_size(self) -> f32 {
        match self {
            Size::Default => style::text::SM,
            Size::Sm => style::text::XS,
        }
    }

    /// `leading-relaxed`
    fn line_height(self) -> f32 {
        self.text_size() * 1.625
    }

    /// The line height of the title (`text-sm`, `text-xs` when small).
    fn title_height(self) -> f32 {
        match self {
            Size::Default => 20.0,
            Size::Sm => 16.0,
        }
    }

    fn inset(self) -> f32 {
        match self {
            Size::Default => 12.0,
            Size::Sm => 10.0,
        }
    }
}

/// The style of a line (`CodeBlockLine variant`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Line {
    /// A plain line.
    #[default]
    Default,
    /// `bg-muted`
    Highlighted,
    /// `bg-muted`, marked with `+`.
    Added,
    /// `bg-destructive/10`, marked with `−`.
    Removed,
}

/// A code block. See the [module documentation](self).
pub struct CodeBlock<'a, Message> {
    lines: Vec<(String, Line)>,
    title: Option<String>,
    title_icon: Option<Icon>,
    actions: Vec<Action<'a, Message>>,
    floating: bool,
    footer: Option<Element<'a, Message>>,
    variant: Variant,
    size: Size,
    line_numbers: bool,
    start_line: usize,
    wrap: bool,
    max_height: Option<f32>,
    language: Option<Language>,
}

/// Splits `code` into lines, treating `\r\n` like `\n` and ignoring the
/// trailing line breaks.
fn split_lines(code: &str) -> Vec<String> {
    code.trim_end_matches(['\r', '\n'])
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
        .collect()
}

/// The number of digits of the largest line number.
fn gutter_digits(start_line: usize, count: usize) -> usize {
    start_line
        .saturating_add(count.saturating_sub(1))
        .to_string()
        .len()
}

/// The line number shown for the line at `index`.
fn line_label(start_line: usize, index: usize) -> String {
    start_line.saturating_add(index).to_string()
}

/// Creates a [`CodeBlock`] showing `code` (`CodeBlockContent`).
pub fn code_block<'a, Message: Clone + 'a>(code: impl AsRef<str>) -> CodeBlock<'a, Message> {
    CodeBlock {
        lines: split_lines(code.as_ref())
            .into_iter()
            .map(|line| (line, Line::Default))
            .collect(),
        title: None,
        title_icon: None,
        actions: Vec::new(),
        floating: false,
        footer: None,
        variant: Variant::Default,
        size: Size::Default,
        line_numbers: false,
        start_line: 1,
        wrap: false,
        max_height: None,
        language: None,
    }
}

impl<'a, Message: Clone + 'a> CodeBlock<'a, Message> {
    /// Sets the title shown in the header (`CodeBlockTitle`).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Shows an icon before the title (`size-3.5 me-1.5`).
    pub fn title_icon(mut self, icon: Icon) -> Self {
        self.title_icon = Some(icon);
        self
    }

    /// Appends an action to the header (`CodeBlockActions`), e.g. an
    /// [`action`] button.
    pub fn action(mut self, action: impl Into<Element<'a, Message>>) -> Self {
        self.actions.push(Action::Element(action.into()));
        self
    }

    /// Appends a copy button (`CodeBlockCopyButton`) producing `on_press`;
    /// `copied` swaps its icon for a check.
    pub fn copy_button(mut self, on_press: Message, copied: bool) -> Self {
        self.actions.push(Action::Copy(on_press, copied));
        self
    }

    /// Floats the actions over the top right corner of the content when
    /// there is no header (`[data-slot=code-block]>&:absolute top-2
    /// end-2`).
    pub fn floating_actions(mut self, floating: bool) -> Self {
        self.floating = floating;
        self
    }

    /// Sets the footer (`CodeBlockFooter`), e.g. a "Show more" button.
    pub fn footer(mut self, footer: impl Into<Element<'a, Message>>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Sets the variant.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Numbers the lines (`lineNumbers`).
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.line_numbers = show;
        self
    }

    /// Sets the number of the first line (`startLine`).
    pub fn start_line(mut self, line: usize) -> Self {
        self.start_line = line;
        self
    }

    /// Wraps long lines instead of scrolling horizontally (`wrap`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Highlights the syntax of the code (`language` of `CodeBlockContent`),
    /// e.g. `"rust"`, `"toml"`, `"bash"`, `"tsx"` or `"json"`: see
    /// [`Language::from_name`]. Other languages, and destructive code
    /// blocks, keep a single color.
    pub fn language(mut self, language: &str) -> Self {
        self.language = Language::from_name(language);
        self
    }

    /// Caps the height of the content, which then scrolls (`max-h-*`).
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }

    /// Sets the style of the line at `index` (from 0).
    pub fn line(mut self, index: usize, line: Line) -> Self {
        if let Some((_, variant)) = self.lines.get_mut(index) {
            *variant = line;
        }
        self
    }

    /// Sets the style of every line with a function of its index and
    /// content.
    pub fn lines_with(mut self, f: impl Fn(usize, &str) -> Line) -> Self {
        for (index, (content, variant)) in self.lines.iter_mut().enumerate() {
            *variant = f(index, content);
        }
        self
    }

    /// Reads a unified diff: lines starting with `+` and `-` become
    /// [`Line::Added`] and [`Line::Removed`], and the first character of
    /// every line is dropped.
    pub fn diff(mut self) -> Self {
        for (content, variant) in &mut self.lines {
            *variant = match content.chars().next() {
                Some('+') => Line::Added,
                Some('-') => Line::Removed,
                _ => Line::Default,
            };

            let mut chars = content.chars();
            chars.next();
            *content = chars.as_str().to_owned();
        }
        self
    }
}

/// An action of the header, built once the variant is known.
enum Action<'a, Message> {
    Element(Element<'a, Message>),
    Copy(Message, bool),
}

/// A ghost `icon-xs` button taking the color of a destructive code block
/// (`text-destructive`), until hovered (`hover:text-foreground`).
fn destructive_action_button<'a, Message: Clone + 'a>(
    icon: Icon,
    on_press: Message,
) -> Button<'a, Message> {
    action_button(icon, on_press).text_color(|theme| tokens(theme).palette.destructive)
}

fn action_button<'a, Message: Clone + 'a>(icon: Icon, on_press: Message) -> Button<'a, Message> {
    icon_button(icon)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconXs)
        .on_press(on_press)
}

/// A ghost `icon-xs` button for the actions of a code block.
pub fn action<'a, Message: Clone + 'a>(icon: Icon, on_press: Message) -> Element<'a, Message> {
    action_button(icon, on_press).into()
}

/// A copy button (`CodeBlockCopyButton`); `copied` shows a check instead.
pub fn copy_button<'a, Message: Clone + 'a>(
    on_press: Message,
    copied: bool,
) -> Element<'a, Message> {
    action(if copied { lucide::CHECK } else { lucide::COPY }, on_press)
}

/// A line of code, highlighted with `tokens` if any. Wrapped lines break
/// between words.
fn code<'a, Message: 'a>(
    content: String,
    tokens: Option<Vec<(std::ops::Range<usize>, Token)>>,
    size: Size,
    wrap: bool,
) -> Element<'a, Message> {
    let piece = move |content: String| {
        text(content)
            .size(size.text_size())
            .font(font::mono())
            .line_height(Pixels(size.line_height()))
    };

    let Some(tokens) = tokens.filter(|_| !content.is_empty()) else {
        let line = piece(if content.is_empty() {
            " ".to_owned()
        } else {
            content
        });

        return if wrap {
            line.width(Length::Fill).into()
        } else {
            line.wrapping(text::Wrapping::None).into()
        };
    };

    // Each piece is a text of its own: the font is monospaced, so they line
    // up like a single text. Spaces are invisible whatever their color:
    // they join the previous piece (or the next one, for the indentation)
    // rather than make a text (to lay out and shape) of their own.
    let mut pieces: Vec<(String, Token)> = Vec::with_capacity(tokens.len());
    let mut indentation = String::new();
    let mut push = |word: &str, token: Token| {
        let blank = word.chars().all(char::is_whitespace);

        match pieces.last_mut() {
            Some((last, _)) if blank => last.push_str(word),
            None if blank => indentation.push_str(word),
            _ => {
                let mut piece = std::mem::take(&mut indentation);
                piece.push_str(word);
                pieces.push((piece, token));
            }
        }
    };

    for (range, token) in tokens {
        let part = &content[range];

        // Wrapped lines break after the spaces that end a word.
        let mut start = 0;
        if wrap {
            let mut in_space = false;
            for (offset, c) in part.char_indices() {
                if c.is_whitespace() {
                    in_space = true;
                } else if in_space {
                    push(&part[start..offset], token);
                    start = offset;
                    in_space = false;
                }
            }
        }
        push(&part[start..], token);
    }

    // A line of spaces only (the content is not empty).
    if pieces.is_empty() {
        pieces.push((indentation, Token::Plain));
    }

    let row = Row::with_children(pieces.into_iter().map(|(word, token)| {
        piece(word)
            .wrapping(text::Wrapping::None)
            .style(move |theme: &Theme| text::Style {
                color: Some(highlight::color(theme, token)),
            })
            .into()
    }));

    if wrap {
        row.width(Length::Fill).wrap().into()
    } else {
        row.into()
    }
}

fn line_background(theme: &Theme, line: Line) -> Option<Background> {
    let p = tokens(theme).palette;

    match line {
        Line::Default => None,
        Line::Highlighted | Line::Added => Some(Background::Color(p.muted)),
        Line::Removed => Some(Background::Color(alpha(p.destructive, 0.1))),
    }
}

/// The `+` or `−` of a diff line (`after:start-1 after:text-muted-foreground`).
fn marker<'a, Message: 'a>(line: Line, size: Size) -> Option<Element<'a, Message>> {
    let symbol = match line {
        Line::Added => "+",
        Line::Removed => "−",
        _ => return None,
    };

    Some(
        container(
            text(symbol)
                .size(size.text_size())
                .font(font::mono())
                .line_height(Pixels(size.line_height()))
                .style(move |theme: &Theme| {
                    let p = tokens(theme).palette;
                    text::Style {
                        color: Some(if line == Line::Removed {
                            p.destructive
                        } else {
                            p.muted_foreground
                        }),
                    }
                }),
        )
        .padding(Padding::ZERO.left(4))
        .into(),
    )
}

impl<'a, Message: Clone + 'a> From<CodeBlock<'a, Message>> for Element<'a, Message> {
    fn from(block: CodeBlock<'a, Message>) -> Self {
        let size = block.size;
        let variant = block.variant;
        let inset = size.inset();
        let line_height = size.line_height();
        let has_header = block.title.is_some() || (!block.actions.is_empty() && !block.floating);
        let has_footer = block.footer.is_some();
        let numbers = block.line_numbers;
        let digits = gutter_digits(block.start_line, block.lines.len());

        let number = move |index: usize| {
            // `before:min-w-6 before:text-end before:text-muted-foreground`
            container(
                text(line_label(block.start_line, index))
                    .size(size.text_size())
                    .font(font::mono())
                    .line_height(Pixels(line_height))
                    .style(|theme: &Theme| text::Style {
                        color: Some(tokens(theme).palette.muted_foreground),
                    }),
            )
            .align_right(Length::Fixed(
                (digits as f32 * size.text_size() * 0.6).max(24.0),
            ))
        };

        // The tokens of every line, when highlighted.
        let mut highlighter = block
            .language
            .filter(|_| variant == Variant::Default)
            .map(Highlighter::new);
        let mut highlights = block
            .lines
            .iter()
            .map(|(content, _)| highlighter.as_mut().map(|h| h.line(content)))
            .collect::<Vec<_>>()
            .into_iter();

        // `px-3 py-3`, `pt-2` under a header, `pb-2` above a footer
        // (`pt-1.5` / `py-2.5` when small).
        let top = match (size, has_header) {
            (Size::Default, true) => 8.0,
            (Size::Sm, true) => 6.0,
            _ => inset,
        };
        let bottom = if has_footer { 8.0 } else { inset };

        let content: Element<'a, Message> = if block.wrap {
            // Wrapped lines have varying heights: each one draws its own
            // background (`-mx-3 px-3`).
            let lines = block
                .lines
                .into_iter()
                .enumerate()
                .map(|(index, (content, line))| {
                    let row = Row::new()
                        .push(numbers.then(|| number(index)))
                        .push(code(content, highlights.next().flatten(), size, true))
                        .spacing(12);

                    let line_row = container(row)
                        .padding([0.0, inset])
                        .width(Length::Fill)
                        .style(move |theme| container::Style {
                            background: line_background(theme, line),
                            ..container::Style::default()
                        });

                    match marker(line, size) {
                        Some(marker) => Stack::new().push(line_row).push(marker).into(),
                        None => line_row.into(),
                    }
                });

            Column::with_children(lines)
                .width(Length::Fill)
                .padding(Padding::ZERO.top(top).bottom(bottom))
                .into()
        } else {
            // The text scrolls horizontally over full-width line
            // backgrounds (`-mx-3 px-3`).
            let backgrounds = Column::with_children(block.lines.iter().map(|(_, line)| {
                let line = *line;
                let background = container(space())
                    .width(Length::Fill)
                    .height(line_height)
                    .style(move |theme| container::Style {
                        background: line_background(theme, line),
                        ..container::Style::default()
                    });

                match marker(line, size) {
                    Some(marker) => Stack::new().push(background).push(marker).into(),
                    None => background.into(),
                }
            }))
            .padding(Padding::ZERO.top(top).bottom(bottom));

            let lines = Column::with_children(block.lines.into_iter().enumerate().map(
                |(index, (content, _))| {
                    Row::new()
                        .push(numbers.then(|| number(index)))
                        .push(code(content, highlights.next().flatten(), size, false))
                        .spacing(12)
                        .into()
                },
            ))
            .padding(Padding::new(inset).top(top).bottom(bottom));

            // `scrollbar-thin`
            let text = scrollable(lines)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(6).scroller_width(6),
                ))
                .style(super::scroll_area::style)
                .width(Length::Fill);

            // The backgrounds come first: they are drawn below the text and
            // size the stack.
            Stack::new()
                .push(backgrounds)
                .push(text)
                .width(Length::Fill)
                .into()
        };

        let content: Element<'a, Message> = match block.max_height {
            Some(height) => container(
                scrollable(content)
                    .direction(scrollable::Direction::Vertical(
                        scrollable::Scrollbar::new().width(6).scroller_width(6),
                    ))
                    .style(super::scroll_area::style)
                    .width(Length::Fill),
            )
            .max_height(height)
            .into(),
            None => content,
        };

        // `CodeBlockContent` is a scrollable `div` with `tabIndex={0}`: a
        // stop of the Tab order, scrolled by the keys once focused.
        let vertical = block.max_height.is_some();

        // `CodeBlockTitle`: `font-sans text-sm font-medium text-foreground`
        let title = block.title.map(|title| {
            Row::new()
                .push(block.title_icon.map(|icon| icon.sized(14)))
                .push(
                    text(title)
                        .size(size.text_size())
                        .line_height(Pixels(size.title_height()))
                        .font(font::medium())
                        .wrapping(text::Wrapping::None),
                )
                .spacing(6)
                .align_y(Alignment::Center)
                .width(Length::Fill)
        });

        let floating = block.floating && title.is_none();

        // `CodeBlockActions`: `gap-1`
        let actions = (!block.actions.is_empty()).then(|| {
            Row::with_children(block.actions.into_iter().map(|action| match action {
                Action::Element(element) => element,
                Action::Copy(on_press, copied) => {
                    let icon = if copied { lucide::CHECK } else { lucide::COPY };

                    let button = match variant {
                        Variant::Default => action_button(icon, on_press),
                        Variant::Destructive => destructive_action_button(icon, on_press),
                    };

                    // Floating: `*:[button]:bg-background *:[button]:ring-1
                    // *:[button]:ring-foreground/10`, a ring that also
                    // replaces the focus ring (`focus-visible:ring-3`); the
                    // focus shows as `border-ring`.
                    if floating {
                        button
                            .ring_with(|theme, _focused| {
                                let t = tokens(theme);

                                Some(Ring {
                                    color: alpha(t.palette.foreground, 0.1),
                                    width: 1.0,
                                    radius: border::radius(ButtonSize::IconXs.radius(&t)),
                                })
                            })
                            .into()
                    } else {
                        button.into()
                    }
                }
            }))
            .spacing(4)
            .align_y(Alignment::Center)
        });

        let (header_actions, floating_actions) = if floating {
            (None, actions)
        } else {
            (actions, None)
        };

        // `gap-2 px-3 pt-3 text-muted-foreground`, actions pulled by
        // `-my-1 -me-1.5`.
        let header = has_header.then(|| {
            focus::outside(
                container(
                    Row::new()
                        .push(title.map(|title| {
                            container(title).style(move |theme: &Theme| {
                                let p = tokens(theme).palette;
                                container::Style {
                                    text_color: Some(match variant {
                                        Variant::Default => p.foreground,
                                        Variant::Destructive => p.destructive,
                                    }),
                                    ..container::Style::default()
                                }
                            })
                        }))
                        .push(space::horizontal())
                        .push(header_actions)
                        .spacing(8)
                        .align_y(Alignment::Center)
                        // The actions are pulled out of the row (`-my-1`).
                        .height(size.title_height()),
                )
                .padding(Padding::new(inset).bottom(0).right(inset - 6.0))
                .style(move |theme: &Theme| {
                    let p = tokens(theme).palette;
                    container::Style {
                        text_color: Some(match variant {
                            Variant::Default => p.muted_foreground,
                            Variant::Destructive => p.destructive,
                        }),
                        ..container::Style::default()
                    }
                }),
            )
        });

        // `gap-2 px-3 pb-3 text-muted-foreground`
        let footer = block.footer.map(|footer| {
            focus::outside(
                container(footer)
                    .padding(Padding::new(inset).top(0))
                    .center_x(Length::Fill)
                    .style(|theme: &Theme| container::Style {
                        text_color: Some(tokens(theme).palette.muted_foreground),
                        ..container::Style::default()
                    }),
            )
        });

        let body: Element<'a, Message> = match floating_actions {
            // `absolute top-2 end-2`, buttons on `bg-background ring-1
            // ring-foreground/10`.
            Some(actions) => {
                let offset = if size == Size::Sm { 6.0 } else { 8.0 };
                let actions = focus::outside(
                    container(container(actions).style(|theme: &Theme| {
                        let t = tokens(theme);
                        // The ring is the buttons' own.
                        container::Style {
                            background: Some(Background::Color(t.palette.background)),
                            border: border::rounded(ButtonSize::IconXs.radius(&t)),
                            ..container::Style::default()
                        }
                    }))
                    .align_right(Length::Fill)
                    .padding(offset),
                );

                let content = scroll_keys(content)
                    .vertical(vertical)
                    .horizontal(true)
                    .focusable(true);

                Element::new(Floating {
                    children: vec![content.into(), actions.into()],
                })
            }
            None => scroll_keys(content)
                .vertical(vertical)
                .horizontal(true)
                .focusable(true)
                .into(),
        };

        let block = container(
            Column::new()
                .push(header)
                .push(body)
                .push(footer)
                .width(Length::Fill),
        )
        .width(Length::Fill)
        // Inside the 1px border.
        .padding(1)
        .clip(true);

        // `has-[>[data-slot=code-block-content]:focus-visible]:ring-3
        // ring-ring/50 border-ring`: the header, footer and actions are left
        // out of the focus within.
        FocusWithin::new(block, move |theme: &Theme, status| {
            let style = self::style(theme, variant);
            let t = tokens(theme);
            let mut border = style.border;

            if status.focused {
                border.color = t.palette.ring;
            }

            focus::Style {
                background: style.background,
                border,
                ring: status
                    .focused
                    .then(|| style::ring(&t, border.radius.top_left)),
                text_color: style.text_color,
            }
        })
        .width(Length::Fill)
        .into()
    }
}

/// The style of a code block.
pub fn style(theme: &Theme, variant: Variant) -> container::Style {
    let t = tokens(theme);
    let p = &t.palette;
    let dark = t.is_dark();

    let (background, text_color, border_color) = match variant {
        Variant::Default => (dark.then(|| alpha(p.input, 0.3)), p.foreground, p.input),
        Variant::Destructive => (
            None,
            p.destructive,
            alpha(p.destructive, if dark { 0.4 } else { 0.3 }),
        ),
    };

    container::Style {
        background: background.map(Background::Color),
        text_color: Some(text_color),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: border::radius(t.radius_lg()),
        },
        ..container::Style::default()
    }
}

/// The content of a code block with its actions laid over its top right
/// corner: they come first in the DOM (and in the Tab order) and are
/// hidden (`opacity-0`) until the pointer is over the block or the focus
/// is within it (`group-hover:opacity-100 group-focus-within:opacity-100`),
/// though still pressable.
struct Floating<'a, Message> {
    /// The content, then the actions.
    children: Vec<Element<'a, Message>>,
}

#[derive(Debug, Default)]
struct FloatingState {
    focus_within: bool,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Floating<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<FloatingState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(FloatingState::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> iced::Size<Length> {
        self.children[0].as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content =
            self.children[0]
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, limits);
        let size = content.size();
        let actions = self.children[1].as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(iced::Size::ZERO, size),
        );

        layout::Node::with_children(size, vec![content, actions])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        // The actions first, like the DOM.
        for index in [1, 0] {
            self.children[index].as_widget_mut().operate(
                &mut tree.children[index],
                layout.children().nth(index).unwrap(),
                renderer,
                operation,
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &iced::Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        // The actions are over the content.
        for index in [1, 0] {
            self.children[index].as_widget_mut().update(
                &mut tree.children[index],
                event,
                layout.children().nth(index).unwrap(),
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }

        let mut focus_within = false;

        for (index, child) in self.children.iter_mut().enumerate() {
            focus_within |= focus::has_focus(
                child,
                &mut tree.children[index],
                layout.children().nth(index).unwrap(),
                renderer,
            );
        }

        let state = tree.state.downcast_mut::<FloatingState>();

        if state.focus_within != focus_within {
            state.focus_within = focus_within;
            shell.request_redraw();
        }

        if let iced::Event::Mouse(mouse::Event::CursorMoved { .. }) = event {
            shell.request_redraw();
        }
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
        let mut children = layout.children();
        let (content, actions) = (children.next().unwrap(), children.next().unwrap());

        self.children[0].as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            content,
            cursor,
            viewport,
        );

        let state = tree.state.downcast_ref::<FloatingState>();

        if state.focus_within || cursor.is_over(layout.bounds()) {
            renderer.with_layer(*viewport, |renderer| {
                self.children[1].as_widget().draw(
                    &tree.children[1],
                    renderer,
                    theme,
                    style,
                    actions,
                    cursor,
                    viewport,
                );
            });
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        [1, 0]
            .into_iter()
            .map(|index| {
                self.children[index].as_widget().mouse_interaction(
                    &tree.children[index],
                    layout.children().nth(index).unwrap(),
                    cursor,
                    viewport,
                    renderer,
                )
            })
            .find(|interaction| *interaction != mouse::Interaction::None)
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        overlay::from_children(
            &mut self.children,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crlf_is_like_lf() {
        assert_eq!(split_lines("a\r\n\r\n"), split_lines("a\n\n"));
        assert_eq!(split_lines("a\r\nb\r\n"), ["a", "b"]);
        assert_eq!(split_lines(""), [""]);
    }

    #[test]
    fn gutter_fits_the_largest_label() {
        assert_eq!(gutter_digits(1, 999), 3);
        assert_eq!(gutter_digits(1, 1000), 4);
        assert_eq!(gutter_digits(1, 0), 1);
        assert_eq!(gutter_digits(0, 0), 1);
        assert_eq!(gutter_digits(10, 1), 2);
    }

    #[test]
    fn line_labels_saturate() {
        assert_eq!(line_label(1, 2), "3");
        assert_eq!(line_label(usize::MAX, 5), usize::MAX.to_string());
    }

    #[test]
    fn crlf_line_count_matches_lf() {
        for lines in [vec![], vec!["a"], vec!["a", "", "b"], vec!["", ""]] {
            for end in 0..3 {
                let lf = lines.join("\n") + &"\n".repeat(end);
                let crlf = lines.join("\r\n") + &"\r\n".repeat(end);

                assert_eq!(split_lines(&lf), split_lines(&crlf));
                assert!(split_lines(&crlf).iter().all(|line| !line.contains('\r')));
            }
        }
    }

    #[test]
    fn gutter_is_as_wide_as_the_largest_label() {
        for start in [0, 1, 9, 10, 98, 99, 100, 999] {
            for count in 1..1200 {
                let last = (start + count - 1).to_string();
                assert_eq!(gutter_digits(start, count), last.len());
            }
        }
    }

    #[test]
    fn reads_diffs() {
        let block = code_block::<()>(" a\n-b\n+c\n").diff();
        let lines: Vec<_> = block.lines.iter().map(|(l, v)| (l.as_str(), *v)).collect();
        assert_eq!(
            lines,
            [
                ("a", Line::Default),
                ("b", Line::Removed),
                ("c", Line::Added)
            ]
        );
    }

    #[test]
    fn line_heights() {
        assert_eq!(Size::Default.line_height(), 22.75);
        assert_eq!(Size::Sm.line_height(), 19.5);
    }
}
