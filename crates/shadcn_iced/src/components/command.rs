//! Fast, composable command menu.
//!
//! Port of <https://ui.shadcn.com/docs/components/command>. The query lives
//! in your state; the command filters its items like cmdk (a fuzzy match,
//! the best items and groups first) and supports the keyboard
//! navigation of cmdk while its search field is focused: <kbd>↑</kbd> and
//! <kbd>↓</kbd> (or <kbd>Ctrl</kbd>+<kbd>N</kbd> / <kbd>Ctrl</kbd>+<kbd>J</kbd>
//! and <kbd>Ctrl</kbd>+<kbd>P</kbd> / <kbd>Ctrl</kbd>+<kbd>K</kbd>),
//! <kbd>PageUp</kbd>, <kbd>PageDown</kbd> and <kbd>Enter</kbd>. A finger
//! selects an item with a tap, and scrolls the list with a drag.
//!
//! ```no_run
//! # use shadcn_iced::command::{command, item};
//! # use shadcn_iced_core::icon::lucide;
//! # #[derive(Clone)] enum Message { Query(String), Calendar }
//! # fn view(query: &str) -> iced::Element<'_, Message> {
//! command(query, Message::Query)
//!     .group("Suggestions", [item("Calendar").icon(lucide::CALENDAR).on_select(Message::Calendar)])
//!     .into()
//! # }
//! ```
use shadcn_iced_core::icon::{Icon, lucide};
use shadcn_iced_core::primitive::{listbox, tracked};
use shadcn_iced_core::theme::alpha;
use shadcn_iced_core::{Element, font, style, tokens};

use iced::widget::{Column, Row, container, scrollable, space, text};
use iced::{Alignment, Background, Length, Padding, Theme, border};

/// An item of a [`Command`].
pub struct Item<Message> {
    label: String,
    icon: Option<Icon>,
    shortcut: Option<String>,
    keywords: Vec<String>,
    on_select: Option<Message>,
}

/// Creates a command [`Item`].
pub fn item<Message>(label: impl Into<String>) -> Item<Message> {
    Item {
        label: label.into(),
        icon: None,
        shortcut: None,
        keywords: Vec::new(),
        on_select: None,
    }
}

impl<Message> Item<Message> {
    /// Sets the icon.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the shortcut hint.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Adds keywords that also match the query.
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords.extend(keywords.into_iter().map(Into::into));
        self
    }

    /// Sets the message produced when the item is selected. Items without
    /// one are disabled.
    pub fn on_select(mut self, message: Message) -> Self {
        self.on_select = Some(message);
        self
    }

    /// How well the item matches the query, from 0 (hidden) to 1: the
    /// `command-score` of cmdk on its label and keywords, a fuzzy match
    /// that ranks the start of words first. An empty query matches every
    /// item.
    fn score(&self, query: &str) -> f64 {
        if query.is_empty() {
            return 1.0;
        }

        let value = if self.keywords.is_empty() {
            self.label.clone()
        } else {
            format!("{} {}", self.label, self.keywords.join(" "))
        };

        command_score(&value, query)
    }

    /// Whether the item matches the query (a fuzzy match, like cmdk).
    pub fn matches(&self, query: &str) -> bool {
        self.score(query) > 0.0
    }
}

/// The `commandScore` of cmdk (after `command-score` by Superhuman): how
/// well `abbreviation` abbreviates `string`, from 0 (it does not) to 1 (an
/// exact match). Matching is case-insensitive, `-` matches a space, and
/// letters at the start of words score higher than the others.
fn command_score(string: &str, abbreviation: &str) -> f64 {
    // Lowercased char by char, keeping the indices of the original.
    let lower = |s: &str| -> Vec<char> {
        s.chars()
            .map(|c| {
                if Scorer::is_space(c) {
                    ' '
                } else {
                    c.to_lowercase().next().unwrap_or(c)
                }
            })
            .collect()
    };

    let mut scorer = Scorer {
        string: string.chars().collect(),
        abbreviation: abbreviation.chars().collect(),
        lower_string: lower(string),
        lower_abbreviation: lower(abbreviation),
        memo: std::collections::HashMap::new(),
    };

    scorer.score(0, 0)
}

struct Scorer {
    string: Vec<char>,
    abbreviation: Vec<char>,
    lower_string: Vec<char>,
    lower_abbreviation: Vec<char>,
    memo: std::collections::HashMap<(usize, usize), f64>,
}

impl Scorer {
    // The weights of `command-score`.
    const CONTINUE_MATCH: f64 = 1.0;
    const SPACE_WORD_JUMP: f64 = 0.9;
    const NON_SPACE_WORD_JUMP: f64 = 0.8;
    const CHARACTER_JUMP: f64 = 0.17;
    const TRANSPOSITION: f64 = 0.1;
    const PENALTY_SKIPPED: f64 = 0.999;
    const PENALTY_CASE_MISMATCH: f64 = 0.9999;
    const PENALTY_NOT_COMPLETE: f64 = 0.99;

    fn is_gap(c: char) -> bool {
        matches!(
            c,
            '\\' | '/' | '_' | '+' | '.' | '#' | '"' | '@' | '[' | '(' | '{' | '&'
        )
    }

    fn is_space(c: char) -> bool {
        c == '-' || c.is_whitespace()
    }

    fn score(&mut self, string_index: usize, abbreviation_index: usize) -> f64 {
        if abbreviation_index == self.abbreviation.len() {
            return if string_index == self.string.len() {
                Self::CONTINUE_MATCH
            } else {
                Self::PENALTY_NOT_COMPLETE
            };
        }

        let key = (string_index, abbreviation_index);

        if let Some(&score) = self.memo.get(&key) {
            return score;
        }

        let letter = self.lower_abbreviation[abbreviation_index];
        let next_letter = self.lower_abbreviation.get(abbreviation_index + 1).copied();
        let mut high_score = 0.0;
        let mut index = self.find(letter, string_index);

        while let Some(i) = index {
            let mut score = self.score(i + 1, abbreviation_index + 1);
            let before = i.checked_sub(1).map(|j| self.string[j]);

            if score > high_score {
                if i == string_index {
                    score *= Self::CONTINUE_MATCH;
                } else if before.is_some_and(Self::is_gap) {
                    score *= Self::NON_SPACE_WORD_JUMP;
                    let skipped = self.skipped(string_index, i, Self::is_gap);

                    if skipped > 0 && string_index > 0 {
                        score *= Self::PENALTY_SKIPPED.powi(skipped);
                    }
                } else if before.is_some_and(Self::is_space) {
                    score *= Self::SPACE_WORD_JUMP;
                    let skipped = self.skipped(string_index, i, Self::is_space);

                    if skipped > 0 && string_index > 0 {
                        score *= Self::PENALTY_SKIPPED.powi(skipped);
                    }
                } else {
                    score *= Self::CHARACTER_JUMP;

                    if string_index > 0 {
                        score *= Self::PENALTY_SKIPPED.powi((i - string_index) as i32);
                    }
                }

                if self.string[i] != self.abbreviation[abbreviation_index] {
                    score *= Self::PENALTY_CASE_MISMATCH;
                }
            }

            let lower_before = i.checked_sub(1).map(|j| self.lower_string[j]);

            if (score < Self::TRANSPOSITION && lower_before == next_letter)
                || (next_letter == Some(letter) && lower_before != Some(letter))
            {
                let transposed = self.score(i + 1, abbreviation_index + 2);

                if transposed * Self::TRANSPOSITION > score {
                    score = transposed * Self::TRANSPOSITION;
                }
            }

            if score > high_score {
                high_score = score;
            }

            index = self.find(letter, i + 1);
        }

        self.memo.insert(key, high_score);

        high_score
    }

    /// The index of `letter` in the lowercased string from `from`.
    fn find(&self, letter: char, from: usize) -> Option<usize> {
        self.lower_string
            .get(from..)?
            .iter()
            .position(|&c| c == letter)
            .map(|i| from + i)
    }

    /// How many characters `is` matches in the string, from `from` to the
    /// character before `to` (`slice(from, to - 1)`).
    fn skipped(&self, from: usize, to: usize, is: fn(char) -> bool) -> i32 {
        let end = to.saturating_sub(1).max(from);

        self.string[from..end].iter().filter(|&&c| is(c)).count() as i32
    }
}

/// A command menu. See the [module documentation](self).
pub struct Command<'a, Message> {
    query: String,
    on_query: Box<dyn Fn(String) -> Message + 'a>,
    placeholder: String,
    groups: Vec<(Option<String>, Vec<Item<Message>>)>,
    empty: String,
    bordered: bool,
    width: Length,
    input_height: f32,
}

/// Creates a [`Command`] with the current query.
pub fn command<'a, Message: Clone + 'a>(
    query: &str,
    on_query: impl Fn(String) -> Message + 'a,
) -> Command<'a, Message> {
    Command {
        query: query.to_owned(),
        on_query: Box::new(on_query),
        placeholder: "Type a command or search...".to_owned(),
        groups: Vec::new(),
        empty: "No results found.".to_owned(),
        bordered: true,
        width: Length::Fill,
        input_height: 32.0,
    }
}

impl<'a, Message: Clone + 'a> Command<'a, Message> {
    /// Appends a group of items with a heading.
    pub fn group(
        mut self,
        heading: impl Into<String>,
        items: impl IntoIterator<Item = Item<Message>>,
    ) -> Self {
        self.groups
            .push((Some(heading.into()), items.into_iter().collect()));
        self
    }

    /// Appends items without heading.
    pub fn items(mut self, items: impl IntoIterator<Item = Item<Message>>) -> Self {
        self.groups.push((None, items.into_iter().collect()));
        self
    }

    /// Sets the placeholder of the search input.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the text shown when nothing matches.
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    /// Draws a border around the command (`border`, as in the shadcn/ui
    /// examples). Defaults to `true`.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Sets the width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the minimum height of the area of the search field (its
    /// `command-input-wrapper`), the field staying `h-8` in its middle.
    /// Defaults to `h-8`.
    pub fn input_height(mut self, height: f32) -> Self {
        self.input_height = height;
        self
    }
}

/// The style of the highlighted item of a command (`data-selected:bg-muted
/// data-selected:text-foreground rounded-sm`).
pub fn highlight(theme: &Theme) -> listbox::Style {
    let t = tokens(theme);

    listbox::Style {
        background: Background::Color(t.palette.muted),
        border: border::rounded(t.radius_sm()),
        text_color: t.palette.foreground,
    }
}

/// The search field of a command: an input group with a search icon
/// (`bg-input/30 border-input/30 h-8 rounded-lg`).
pub fn search_field<'a, Message: Clone + 'a>(
    placeholder: &str,
    query: &str,
    on_query: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    container(
        Row::new()
            .push(lucide::SEARCH.sized(16).style(|theme: &Theme| text::Style {
                color: Some(alpha(tokens(theme).palette.foreground, 0.5)),
            }))
            .push(
                super::input::input(placeholder, query)
                    .on_input(on_query)
                    .chromeless(true)
                    // `text-sm`, whatever the window.
                    .text_size(style::text::SM)
                    .padding(Padding::ZERO.top(6).bottom(6)),
            )
            .spacing(6)
            .align_y(Alignment::Center),
    )
    // The 1px border, `pl-2` before the icon.
    .padding(Padding::ZERO.left(9).right(1))
    .height(32)
    .center_y(32)
    .width(Length::Fill)
    .style(|theme: &Theme| {
        let t = tokens(theme);

        container::Style {
            background: Some(Background::Color(alpha(t.palette.input, 0.3))),
            border: style::border(alpha(t.palette.input, 0.3), t.radius_lg()),
            ..container::Style::default()
        }
    })
    .into()
}

impl<'a, Message: Clone + 'a> From<Command<'a, Message>> for Element<'a, Message> {
    fn from(command: Command<'a, Message>) -> Self {
        let query = command.query.clone();

        // `p-1 pb-0`
        let input = container(search_field(
            &command.placeholder,
            &command.query,
            command.on_query,
        ))
        .padding(Padding::new(4.0).bottom(0))
        .height(command.input_height.max(32.0) + 4.0)
        .center_y(command.input_height.max(32.0) + 4.0);

        // The first item is highlighted again whenever the query changes.
        let mut list = listbox::Listbox::new(highlight)
            .width(Length::Fill)
            .highlight_first(true)
            .clear_on_leave(false)
            .vim_bindings(true)
            .key(&query);

        let mut visible_groups = 0;

        let separator =
            || {
                container(container(space().width(Length::Fill).height(1)).style(
                    |theme: &Theme| container::Style {
                        background: Some(Background::Color(tokens(theme).palette.border)),
                        ..container::Style::default()
                    },
                ))
                // `-mx-1`: through the `p-1` of the groups, clipped by the
                // list (`overflow-x-hidden`).
                .padding(Padding::ZERO.left(-4.0).right(-4.0))
            };

        // Like cmdk, the items matching the query, the best ones first in
        // each group, and the groups with the best items first (stable
        // sorts: equal scores keep their order).
        let mut groups: Vec<_> = command
            .groups
            .into_iter()
            .filter_map(|(heading, items)| {
                let mut items: Vec<_> = items
                    .into_iter()
                    .map(|item| (item.score(&query), item))
                    .filter(|(score, _)| *score > 0.0)
                    .collect();

                items.sort_by(|(a, _), (b, _)| b.total_cmp(a));

                let best = items.first()?.0;

                Some((best, heading, items.into_iter().map(|(_, item)| item)))
            })
            .collect();

        groups.sort_by(|(a, ..), (b, ..)| b.total_cmp(a));

        for (_, heading, items) in groups {
            if visible_groups > 0 {
                list = list.push(separator());
            }

            visible_groups += 1;

            // `p-1`
            list = list.push(space().height(4));

            if let Some(heading) = heading {
                // `px-2 py-1.5 text-xs font-medium text-muted-foreground`
                list = list.push(
                    container(
                        text(heading)
                            .size(style::text::XS)
                            .line_height(iced::Pixels(16.0))
                            .font(font::medium())
                            .style(|theme: &Theme| text::Style {
                                color: Some(tokens(theme).palette.muted_foreground),
                            }),
                    )
                    .padding([6, 8]),
                );
            }

            for item in items {
                let disabled = item.on_select.is_none();
                let color = move |theme: &Theme| {
                    disabled.then(|| {
                        alpha(
                            tokens(theme).palette.popover_foreground,
                            style::DISABLED_OPACITY,
                        )
                    })
                };

                let row = Row::new()
                    .push(item.icon.map(|icon| {
                        icon.sized(16).style(move |theme: &Theme| text::Style {
                            color: color(theme),
                        })
                    }))
                    .push(
                        text(item.label)
                            .size(style::text::SM)
                            .line_height(iced::Pixels(20.0))
                            .style(move |theme: &Theme| text::Style {
                                color: color(theme),
                            }),
                    )
                    .spacing(8)
                    .align_y(Alignment::Center);

                // `ml-auto text-xs tracking-widest text-muted-foreground
                // group-data-selected:text-foreground`; `tracking-widest` is
                // `0.1em`.
                let shortcut = item.shortcut.map(|shortcut| {
                    tracked(shortcut, style::text::XS, iced::Pixels(16.0), None, 1.2).into()
                });

                // `gap-2 px-2 py-1.5`
                list = list.item(
                    listbox::row(row, shortcut)
                        .spacing(16.0)
                        .padding([6, 8])
                        .trailing_color(|theme, highlighted| {
                            if highlighted {
                                highlight(theme).text_color
                            } else {
                                tokens(theme).palette.muted_foreground
                            }
                        }),
                    item.on_select,
                );
            }

            list = list.push(space().height(4));
        }

        let body: Element<'a, Message> = if visible_groups == 0 {
            // `py-6 text-center text-sm`
            container(
                text(command.empty)
                    .size(style::text::SM)
                    .line_height(iced::Pixels(20.0)),
            )
            .padding([24, 0])
            .center_x(Length::Fill)
            .into()
        } else {
            // `max-h-72`
            container(
                scrollable(list.padding([0, 4]))
                    .direction(scrollable::Direction::Vertical(
                        // `no-scrollbar`
                        scrollable::Scrollbar::new().width(0).scroller_width(0),
                    ))
                    .style(super::scroll_area::style),
            )
            .max_height(288)
            .into()
        };

        let bordered = command.bordered;

        // The keys move the highlight while the search field is focused, and
        // the highlighted item scrolls into view.
        let content = listbox::region(Column::new().push(input).push(body).width(Length::Fill))
            .focus_within(true);

        // `rounded-xl bg-popover p-1`, inside the border.
        container(content)
            .padding(if bordered { 5 } else { 4 })
            .width(command.width)
            .style(move |theme: &Theme| {
                let t = tokens(theme);

                container::Style {
                    background: Some(Background::Color(t.palette.popover)),
                    text_color: Some(t.palette.popover_foreground),
                    border: if bordered {
                        style::border(t.palette.border, t.radius_xl())
                    } else {
                        style::rounded(t.radius_xl())
                    },
                    ..container::Style::default()
                }
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Scores computed by the `commandScore` of cmdk 1.1.1.
    #[test]
    fn command_score_matches_cmdk() {
        let cases = [
            ("Calendar", "cal", 0.989901_f64),
            ("Calendar", "clnd", 0.0285509512303389_f64),
            ("Calendar", "Cal", 0.99_f64),
            ("Calendar", "calendar", 0.9999_f64),
            ("Calendar", "x", 0.0_f64),
            ("Search Emoji", "se", 0.989901_f64),
            ("Search Emoji", "emoji", 0.89991_f64),
            ("Search Emoji", "sem", 0.8908218089100001_f64),
            ("Calculator", "calc", 0.989901_f64),
            ("Profile", "pf", 0.16794677194317_f64),
            ("Settings", "stg", 0.028493877878829454_f64),
            ("Billing", "bill", 0.989901_f64),
            ("git-commit", "gc", 0.891_f64),
            ("git commit", "g-c", 0.16794677194317_f64),
            ("foo/bar_baz", "fbb", 0.6336_f64),
            ("foo.bar", "fb", 0.792_f64),
            ("Calendar", "acl", 0.099_f64),
            ("abab", "ab", 0.99_f64),
            ("aab", "ab", 0.17_f64),
            ("Calendar", "cal ", 0.0_f64),
            ("Calendar", " ", 0.0_f64),
            ("New File", "nf", 0.8908218089100001_f64),
            ("Hello World", "hw", 0.8908218089100001_f64),
            ("Hello World", "wor", 0.8909109000000001_f64),
            ("Calendar date schedule", "date", 0.891_f64),
            ("SIZE", "size", 0.9996000599960002_f64),
            ("abc", "cba", 0.0_f64),
            ("mississippi", "ssi", 0.1683_f64),
            ("éclair", "É", 0.989901_f64),
            ("Calendar", "lc", 0.0_f64),
            (
                "Settings Preferences Options",
                "pref",
                0.8909109000000001_f64,
            ),
            ("a-b-c-d", "abcd", 0.7290000000000001_f64),
            ("xyzzy", "yz", 0.1683_f64),
            ("the quick brown fox", "qbf", 0.7217100000000001_f64),
            ("ab cd ef", "acf", 0.15254145884700002_f64),
            ("a b", "ba", 0.0_f64),
            // Skipped words and transpositions.
            ("a b c", "c", 0.9_f64),
            ("a/b/c", "c", 0.8_f64),
            ("a/b/c", "ac", 0.7992_f64),
            ("a b c", "ac", 0.8991_f64),
            ("a/b c", "ac", 0.9_f64),
            ("x/a/b/c", "xac", 0.63936_f64),
            ("a b-c d", "ad", 0.8982009000000001_f64),
            ("ab/cd/ef", "ae", 0.791208_f64),
            ("abcdef", "af", 0.16932101932017002_f64),
            ("/a/b", "b", 0.8_f64),
            ("a.b.c.d", "ad", 0.7984008_f64),
            ("x a b c", "xc", 0.8982009000000001_f64),
            ("x/a/b/c", "xc", 0.7984008_f64),
            ("ab", "ba", 0.1_f64),
            ("abc", "bac", 0.1_f64),
            ("hello", "hlelo", 0.1_f64),
            ("hello", "ll", 0.1683_f64),
            ("hello", "hll", 0.1681317_f64),
            ("book", "bok", 0.16983_f64),
            ("aba", "aa", 0.16983_f64),
            ("abba", "bb", 0.1683_f64),
            ("balloon", "lloon", 0.17_f64),
            ("coffee", "cofe", 0.16966017000000003_f64),
            ("coffee", "coffe", 0.99_f64),
            ("ab", "aab", 0.1_f64),
            ("xaab", "aab", 0.17_f64),
            ("aaa", "aa", 0.99_f64),
            ("kayak", "kk", 0.16949050983000002_f64),
            ("abcabc", "cba", 0.099_f64),
            ("Calendar", "clae", 0.09899010000000001_f64),
            ("Settings", "ttes", 0.0_f64),
        ];

        for (string, abbreviation, expected) in cases {
            let score = command_score(string, abbreviation);

            assert!(
                (score - expected).abs() < 1e-12,
                "{string:?} / {abbreviation:?}: {score}, not {expected}"
            );
        }
    }

    #[test]
    fn items_are_scored_on_their_label_and_keywords() {
        let calendar = item::<()>("Calendar").keywords(["date", "schedule"]);

        assert_eq!(calendar.score(""), 1.0);
        assert!(calendar.matches("clnd"));
        assert!(calendar.matches("sched"));
        assert!(!calendar.matches("x"));
    }

    proptest! {
        #[test]
        fn command_score_is_bounded_and_finds_subsequences(
            string in "[a-cA-C _./-]{0,16}",
            picks in proptest::collection::vec(any::<bool>(), 0..16),
        ) {
            let abbreviation: String = string
                .chars()
                .zip(picks.iter().chain(std::iter::repeat(&false)))
                .filter(|(_, pick)| **pick)
                .map(|(c, _)| c)
                .collect();

            let score = command_score(&string, &abbreviation);
            prop_assert!((0.0..=1.0).contains(&score));

            // Any subsequence of the string (in any case) matches it.
            if !abbreviation.is_empty() {
                prop_assert!(score > 0.0, "{:?} in {:?}", abbreviation, string);
                prop_assert!(command_score(&string, &abbreviation.to_uppercase()) > 0.0);
            }

            prop_assert!(command_score(&string, "z") == 0.0);
        }
    }
}
