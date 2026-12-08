//! A container that groups related buttons together with consistent styling.
//!
//! Port of <https://ui.shadcn.com/docs/components/button-group>.
//!
//! ```no_run
//! # use shadcn_iced::button::{button, Variant};
//! # use shadcn_iced::button_group::button_group;
//! # #[derive(Clone)] enum Message { Archive, Report }
//! # fn view<'a>() -> iced::Element<'a, Message> {
//! button_group([
//!     button("Archive").variant(Variant::Outline).on_press(Message::Archive),
//!     button("Report").variant(Variant::Outline).on_press(Message::Report),
//! ])
//! .into()
//! # }
//! ```
//!
//! Groups also hold text segments ([`ButtonGroup::text`]) and separators
//! ([`ButtonGroup::separator`]). Put several groups in a row with `gap-2`
//! to nest them.
use super::button::Button;

use shadcn_iced_core::{Element, font, style, tokens};

use iced::advanced::Widget as _;
use iced::widget::{Column, Row, container, space, text};
use iced::{Background, Length, Theme};

/// The direction of a [`ButtonGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Orientation {
    /// Side by side.
    #[default]
    Horizontal,
    /// Stacked.
    Vertical,
}

enum Item<'a, Message> {
    Button(Button<'a, Message>),
    Text(String),
    Separator,
}

/// A group of joined buttons. See the [module documentation](self).
pub struct ButtonGroup<'a, Message> {
    items: Vec<Item<'a, Message>>,
    orientation: Orientation,
}

/// Creates a [`ButtonGroup`].
pub fn button_group<'a, Message: Clone + 'a>(
    buttons: impl IntoIterator<Item = Button<'a, Message>>,
) -> ButtonGroup<'a, Message> {
    ButtonGroup {
        items: buttons.into_iter().map(Item::Button).collect(),
        orientation: Orientation::Horizontal,
    }
}

impl<'a, Message: Clone + 'a> ButtonGroup<'a, Message> {
    /// Sets the orientation.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Appends a button.
    pub fn push(mut self, button: Button<'a, Message>) -> Self {
        self.items.push(Item::Button(button));
        self
    }

    /// Appends a text segment (`ButtonGroupText`).
    pub fn text(mut self, label: impl Into<String>) -> Self {
        self.items.push(Item::Text(label.into()));
        self
    }

    /// Appends a separator (`ButtonGroupSeparator`), e.g. between two
    /// secondary buttons.
    pub fn separator(mut self) -> Self {
        self.items.push(Item::Separator);
        self
    }
}

impl<'a, Message: Clone + 'a> From<ButtonGroup<'a, Message>> for Element<'a, Message> {
    fn from(group: ButtonGroup<'a, Message>) -> Self {
        let count = group.items.len();
        let vertical = group.orientation == Orientation::Vertical;

        // Every item but the first loses its leading border (`border-l-0`):
        // it overlaps the previous one by a pixel instead, but for a
        // separator, which follows the full border of the previous item.
        let items: Vec<(Element<'a, Message>, f32)> = group
            .items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let position = style::Position::of(index, count);

                match item {
                    Item::Button(button) => (button.position(position, vertical).into(), -1.0),
                    Item::Text(label) => (segment(label, position, vertical), -1.0),
                    Item::Separator => (separator(vertical), 0.0),
                }
            })
            .collect();

        // `items-stretch`: nested from the end, each item with the space
        // before the next one.
        let mut items = items.into_iter().rev();
        let Some((last, mut gap)) = items.next() else {
            return Row::<Element<'a, Message>>::new()._boxed();
        };

        items.fold(last, |next, (item, spacing)| {
            let pair: Element<'a, Message> = match group.orientation {
                Orientation::Horizontal => Row::with_children([item, next])
                    .spacing(gap)
                    .height(Length::Shrink)
                    ._boxed(),
                Orientation::Vertical => Column::with_children([item, next])
                    .spacing(gap)
                    .width(Length::Shrink)
                    ._boxed(),
            };

            gap = spacing;
            pair
        })
    }
}

/// A text segment of a button group (`ButtonGroupText`): `bg-muted gap-2
/// rounded-lg border px-2.5 text-sm font-medium`.
pub fn group_text<'a, Message: 'a>(label: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    segment(label, style::Position::Alone, false)
}

fn segment<'a, Message: 'a>(
    label: impl text::IntoFragment<'a>,
    position: style::Position,
    vertical: bool,
) -> Element<'a, Message> {
    // `px-2.5`, plus the border: iced draws it inside of the padding.
    container(text(label).size(style::text::SM).font(font::medium()))
        .padding([0, 11])
        .center_y(Length::Fixed(32.0))
        .style(move |theme: &Theme| {
            let t = tokens(theme);
            let radius = t.radius_lg();
            let mut border = style::border(t.palette.border, radius);

            border.radius = if vertical {
                position.vertical_radius(radius)
            } else {
                position.radius(radius)
            };

            container::Style {
                background: Some(Background::Color(t.palette.muted)),
                border,
                ..container::Style::default()
            }
        })
        ._boxed()
}

/// `ButtonGroupSeparator`: a `bg-input` line, inset by `my-px`.
fn separator<'a, Message: 'a>(vertical: bool) -> Element<'a, Message> {
    let line = container(space())
        .width(if vertical {
            Length::Fill
        } else {
            Length::Fixed(1.0)
        })
        .height(if vertical {
            Length::Fixed(1.0)
        } else {
            Length::Fill
        })
        .style(|theme: &Theme| container::Style {
            background: Some(Background::Color(tokens(theme).palette.input)),
            ..container::Style::default()
        });

    container(line)
        .padding(if vertical { [0, 1] } else { [1, 0] })
        .width(if vertical {
            Length::Fill
        } else {
            Length::Fixed(1.0)
        })
        .height(if vertical {
            Length::Fixed(1.0)
        } else {
            Length::Fill
        })
        ._boxed()
}
