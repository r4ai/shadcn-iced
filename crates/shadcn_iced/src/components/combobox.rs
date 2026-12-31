//! Autocomplete input with a list of suggestions.
//!
//! Port of <https://ui.shadcn.com/docs/components/combobox> (Base UI
//! combobox): an input with a trigger button, opening a list of the items
//! matching what has been typed. The query lives in your state.
//!
//! Like the Base UI combobox, the input is the only stop of
//! <kbd>Tab</kbd>: <kbd>↓</kbd> or <kbd>Alt</kbd>+<kbd>↓</kbd> open the
//! list from it, <kbd>↑</kbd>, <kbd>↓</kbd>, <kbd>Home</kbd>,
//! <kbd>End</kbd>, <kbd>PageUp</kbd> and <kbd>PageDown</kbd> move the
//! highlight (typing clears it), and <kbd>Space</kbd> types into the input
//! rather than selecting. The whole list opens on the selected item.
//! <kbd>Tab</kbd> closes the list and moves on from the input, and
//! <kbd>Escape</kbd> closes the list, then empties
//! the input on the closed list ([`Combobox::on_clear`]). Once the list
//! closes, however it closes, the query is dropped and the input shows the
//! selection again. A finger selects an option with a tap, and scrolls the
//! list with a drag.
//!
//! ```no_run
//! # use shadcn_iced::combobox::combobox;
//! # #[derive(Clone)] enum Message { Query(String), Framework(&'static str), Clear }
//! # fn view<'a>(query: &'a str, framework: Option<&'static str>) -> iced::Element<'a, Message> {
//! combobox(framework, Message::Framework, query, Message::Query)
//!     .on_clear(Message::Clear)
//!     .placeholder("Select a framework")
//!     .option("next", "Next.js")
//!     .option("svelte", "SvelteKit")
//!     .into()
//! # }
//! ```
use super::button::{self, Size, Variant};
use super::menu::{self, menu_tokens};

use shadcn_iced_core::icon::lucide;
use shadcn_iced_core::primitive::anchored::toggle;
use shadcn_iced_core::primitive::focus::{self, FocusWithin};
use shadcn_iced_core::primitive::keys::keys;
use shadcn_iced_core::primitive::{Align, Anchored, Pressable, Side, listbox};
use shadcn_iced_core::theme::alpha;
use shadcn_iced_core::{Element, style, tokens};

use iced::keyboard::{self, key};
use iced::widget::{Row, container, scrollable, text};
use iced::{Alignment, Length, Padding, Theme};

/// A combobox. See the [module documentation](self).
pub struct Combobox<'a, T, Message> {
    selected: Option<T>,
    on_select: Box<dyn Fn(T) -> Message + 'a>,
    query: String,
    on_query: Box<dyn Fn(String) -> Message + 'a>,
    on_clear: Option<Message>,
    options: Vec<(T, String)>,
    placeholder: String,
    empty: String,
    width: f32,
    disabled: bool,
    invalid: bool,
}

/// Creates a [`Combobox`]. The search query is kept in your state.
pub fn combobox<'a, T: Clone + PartialEq + 'a, Message: Clone + 'a>(
    selected: Option<T>,
    on_select: impl Fn(T) -> Message + 'a,
    query: &str,
    on_query: impl Fn(String) -> Message + 'a,
) -> Combobox<'a, T, Message> {
    Combobox {
        selected,
        on_select: Box::new(on_select),
        query: query.to_owned(),
        on_query: Box::new(on_query),
        on_clear: None,
        options: Vec::new(),
        placeholder: String::new(),
        empty: "No items found.".to_owned(),
        width: 200.0,
        disabled: false,
        invalid: false,
    }
}

impl<'a, T: Clone + PartialEq + 'a, Message: Clone + 'a> Combobox<'a, T, Message> {
    /// Appends an option.
    pub fn option(mut self, value: T, label: impl Into<String>) -> Self {
        self.options.push((value, label.into()));
        self
    }

    /// Sets the placeholder of the input.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the placeholder of the input. The Base UI combobox has no
    /// separate search field, so this is the same as [`Self::placeholder`].
    pub fn search_placeholder(self, placeholder: impl Into<String>) -> Self {
        self.placeholder(placeholder)
    }

    /// Sets the text shown when nothing matches (`ComboboxEmpty`).
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    /// Sets the width of the input. The list is at least as wide.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets the message produced when the input is emptied while an option
    /// is selected, in place of an empty query, and by <kbd>Escape</kbd> on
    /// the closed list: it should clear both the selection and the query.
    /// Like the Base UI combobox, emptying the input then clears the
    /// selection; without it, the input shows the selected label again.
    pub fn on_clear(mut self, message: Message) -> Self {
        self.on_clear = Some(message);
        self
    }

    /// Disables the combobox.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the combobox as invalid (`aria-invalid`).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl<'a, T: Clone + PartialEq + 'a, Message: Clone + 'a> From<Combobox<'a, T, Message>>
    for Element<'a, Message>
{
    fn from(combobox: Combobox<'a, T, Message>) -> Self {
        let selected_label = combobox
            .options
            .iter()
            .find(|(value, _)| Some(value) == combobox.selected.as_ref())
            .map(|(_, label)| label.clone());

        // The input shows the query while typing, the selection otherwise.
        let value = if combobox.query.is_empty() {
            selected_label.clone().unwrap_or_default()
        } else {
            combobox.query.clone()
        };

        let filter = (!combobox.query.is_empty()
            && Some(&combobox.query) != selected_label.as_ref())
        .then(|| combobox.query.trim().to_owned());

        let disabled = combobox.disabled;
        let invalid = combobox.invalid;

        let mut input = super::input::input(&combobox.placeholder, &value)
            .chromeless(true)
            // `px-2.5`, `pr-1.5` before the addon (inside the 1px border of
            // the group), like the input of an input group.
            .padding(Padding {
                top: 5.0,
                right: 6.0,
                bottom: 5.0,
                left: 10.0,
            });

        let on_query: std::rc::Rc<dyn Fn(String) -> Message + 'a> = combobox.on_query.into();
        // Escape on the closed list, like Base UI, empties the input and
        // clears the selection: `on_clear`, or else the query. With nothing
        // to clear, it is left to a dialog around it.
        let on_escape = if combobox.query.is_empty() {
            let selected = combobox.selected.is_some();
            combobox.on_clear.clone().filter(|_| selected)
        } else {
            let on_clear = combobox.on_clear.clone();
            Some(on_clear.unwrap_or_else(|| on_query(String::new())))
        };

        if !disabled {
            let on_query = on_query.clone();

            input = match combobox.on_clear.filter(|_| selected_label.is_some()) {
                Some(on_clear) => input.on_input(move |query| {
                    if query.is_empty() {
                        on_clear.clone()
                    } else {
                        on_query(query)
                    }
                }),
                None => input.on_input(move |query| on_query(query)),
            };
        }

        // `InputGroupButton size="icon-xs" variant="ghost"` at `pr-2
        // mr-[-0.3rem]`, its chevron `size-4 text-muted-foreground`.
        //
        // The button of a ghost `Button`, but out of the tab order
        // (`tabIndex={-1}`, like the trigger of a Base UI combobox): the
        // keyboard opens the list from the input (`ArrowDown`,
        // `Alt+ArrowDown`), so the chevron is for the pointer only.
        let size = Size::IconXs;
        let trigger = Pressable::new(
            container(
                Row::new()
                    .push(
                        lucide::CHEVRON_DOWN
                            .sized(16)
                            .style(|theme: &Theme| text::Style {
                                color: Some(tokens(theme).palette.muted_foreground),
                            }),
                    )
                    .align_y(Alignment::Center)
                    .height(Length::Fill),
            )
            .center_x(Length::Fill)
            .height(Length::Fill),
        )
        .disabled(disabled)
        .width(size.height())
        .height(size.height())
        // The 1px transparent border.
        .padding(Padding::ZERO.left(1).right(1))
        .press_offset(1.0)
        .clip_background(true)
        .style(move |theme, status| {
            let mut style = button::style(theme, status, Variant::Ghost);
            style.border.radius = iced::border::radius(size.radius(&tokens(theme)));
            style
        });

        // `InputGroup`: `h-8 rounded-lg border border-input dark:bg-input/30`,
        // with `border-ring ring-3 ring-ring/50` while the input is focused.
        let field = FocusWithin::new(
            Row::new()
                .push(input)
                // Only the trigger opens and closes the list on click.
                .push(container(toggle(trigger)).padding(Padding::ZERO.right(3)))
                .align_y(Alignment::Center),
            move |theme: &Theme, status| focus::Style {
                text_color: disabled
                    .then(|| alpha(tokens(theme).palette.foreground, style::DISABLED_OPACITY)),
                ..super::input_group::style(theme, status, invalid, disabled)
            },
        )
        .padding(1)
        .width(combobox.width)
        .height(32);

        let on_select = &combobox.on_select;
        let selected = combobox.selected.clone();

        // Typing clears the highlight, like a Base UI combobox without
        // `autoHighlight`: the arrows then start from the first match. The
        // whole list opens on the selected item, if any.
        let highlighted = combobox
            .options
            .iter()
            .position(|(value, _)| filter.is_none() && Some(value) == selected.as_ref());
        let mut list = listbox::Listbox::new(menu::highlight)
            .key(&filter)
            .highlighted(highlighted);
        let mut count = 0;

        // The query is dropped before the item is selected: to some
        // applications, an empty query clears the selection.
        if !combobox.query.is_empty() {
            list = list.before_select(on_query(String::new()));
        }

        for (value, label) in combobox.options {
            if let Some(filter) = &filter
                && !contains(&label, filter)
            {
                continue;
            }

            count += 1;

            let is_selected = selected.as_ref() == Some(&value);

            // `absolute right-2 size-4`
            let check = container(is_selected.then(|| lucide::CHECK.sized(16)))
                .width(16)
                .into();

            // `gap-2 rounded-md py-1 pr-8 pl-1.5 text-sm`
            list = list.item(
                listbox::row(
                    text(label)
                        .size(style::text::SM)
                        .line_height(iced::Pixels(20.0))
                        .wrapping(text::Wrapping::None),
                    Some(check),
                )
                .spacing(8.0)
                .padding(menu::ITEM_PADDING.right(8)),
                Some(on_select(value)),
            );
        }

        let body: Element<'a, Message> = if count == 0 {
            // `py-2 text-center text-sm text-muted-foreground`
            container(
                text(combobox.empty)
                    .size(style::text::SM)
                    .line_height(iced::Pixels(20.0))
                    .style(|theme: &Theme| text::Style {
                        color: Some(menu_tokens(theme).palette.muted_foreground),
                    }),
            )
            .padding([8, 0])
            .center_x(Length::Fill)
            .into()
        } else {
            // `max-h-72 p-1`, no scrollbar.
            listbox::region(scrollable(list.padding(4).width(Length::Fill)).direction(
                scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(0).scroller_width(0),
                ),
            ))
            .into()
        };

        // `min-w-[calc(var(--anchor-width)+--spacing(7))] rounded-lg
        // shadow-md ring-1`, where the anchor is the input: the group less
        // its border and the addon (`pr-2 mr-[-0.3rem]` and a `size-6`
        // button).
        let anchor_width = combobox.width - 2.0 - (8.0 - 4.8 + 24.0);
        let popup = menu::shadow(
            container(body)
                .padding(1)
                .width(anchor_width + 28.0 + 2.0)
                .max_height(288)
                .style(menu::panel),
            false,
        );

        if disabled {
            return field.into();
        }

        // `side="bottom" align="start" sideOffset={6}`; the chevron, typing
        // or `ArrowDown` open the list, not a click on the input.
        let anchored = Anchored::new(field, popup)
            .combobox()
            .side(Side::Bottom)
            .align(Align::Start)
            .offset(6.0)
            // `ring-1` around the panel, which is aligned with the input,
            // inside the 1px border of the group.
            .outset(1.0)
            .align_offset(1.0)
            .close_on_select(true)
            // `ArrowDown` opens the list on its selected item, and moves the
            // highlight from none to the first item otherwise.
            .replay_opening_arrow(highlighted.is_none());

        // Once the list closes, the input shows the selection again (or
        // nothing), like Base UI: the query typed is dropped, an item
        // selected (see above) or not.
        let anchored = if combobox.query.is_empty() {
            anchored
        } else {
            anchored.on_close(on_query(String::new()))
        };

        // The open list takes the `Escape` that closes it.
        keys(anchored, move |key, modifiers| {
            on_escape.clone().filter(|_| {
                *key == keyboard::Key::Named(key::Named::Escape) && modifiers.is_empty()
            })
        })
        .only_focused()
        .into()
    }
}

/// Whether `label` contains `query` like the default filter of a Base UI
/// combobox: an `Intl.Collator` with `sensitivity: "base"` and
/// `ignorePunctuation`, comparing `query` with each slice of `label` of its
/// length. Case and the accents of Latin letters do not count (`jose`
/// matches `José`, `lodz` matches `Łódź`), nor do spaces and punctuation in
/// the slice compared (`next js` matches `Next.js`, but `nextjs` does not).
fn contains(label: &str, query: &str) -> bool {
    let query: Vec<char> = query.chars().collect();

    if query.is_empty() {
        return true;
    }

    let key = |chars: &[char]| -> Vec<char> {
        chars
            .iter()
            .filter(|c| !is_ignorable(**c))
            .map(|c| fold(*c))
            .collect()
    };
    let query_key = key(&query);
    let label: Vec<char> = label.chars().collect();

    label
        .windows(query.len())
        .any(|window| key(window) == query_key)
}

/// The characters a collator ignoring punctuation skips: spaces,
/// punctuation (not symbols such as `$` or `+`), and combining marks (an
/// accent, at the base strength).
fn is_ignorable(c: char) -> bool {
    matches!(
        c,
        ' ' | '!' | '"' | '#' | '%' | '&' | '\'' | '(' | ')' | '*' | ',' | '-' | '.' | '/' | ':'
            | ';' | '?' | '@' | '[' | '\\' | ']' | '_' | '{' | '}'
            | '\u{00a0}' | '\u{00a1}' | '\u{00ab}' | '\u{00b7}' | '\u{00bb}' | '\u{00bf}'
            | '\u{2010}'..='\u{2014}' | '\u{2018}' | '\u{2019}' | '\u{201c}' | '\u{201d}'
            | '\u{2026}' | '\u{3000}' | '\u{0300}'..='\u{036f}'
    ) || c.is_whitespace()
}

/// A letter at the base strength of a collator: lowercase, and without the
/// accents of the Latin letters of Latin-1 and Latin Extended-A and -B.
fn fold(c: char) -> char {
    const ACCENTED: [(char, &str); 19] = [
        ('a', "àáâãäåāăąǎǟǡǻȁȃȧ"),
        ('c', "çćĉċč"),
        ('d', "ðďđ"),
        ('e', "èéêëēĕėęěȅȇȩ"),
        ('g', "ĝğġģǧǵ"),
        ('h', "ĥħȟ"),
        ('i', "ìíîïĩīĭįǐȉȋ"),
        ('j', "ĵǰ"),
        ('k', "ķǩ"),
        ('l', "ĺļľŀł"),
        ('n', "ñńņňǹ"),
        ('o', "òóôõöøōŏőơǒǫǭǿȍȏȫȭȯȱ"),
        ('r', "ŕŗřȑȓ"),
        ('s', "śŝşšſș"),
        ('t', "ţťț"),
        ('u', "ùúûüũūŭůűųưǔǖǘǚǜȕȗ"),
        ('w', "ŵ"),
        ('y', "ýÿŷȳ"),
        ('z', "źżž"),
    ];

    let lower = c.to_lowercase().next().unwrap_or(c);

    ACCENTED
        .iter()
        .find(|(_, letters)| ('\u{c0}'..'\u{250}').contains(&c) && letters.contains(lower))
        .map_or(lower, |(base, _)| *base)
}

#[cfg(test)]
mod tests {
    use super::contains;
    use proptest::prelude::*;

    /// Results of the `contains` filter of Base UI 1.9 (`Intl.Collator` of
    /// Node 22).
    #[test]
    fn contains_matches_base_ui() {
        let cases = [
            ("Next.js", "next", true),
            ("Next.js", "next.js", true),
            ("Next.js", "next js", true),
            ("Next.js", "nextjs", false),
            ("Next.js", "NEXT", true),
            ("José", "jose", true),
            ("José", "JOSÉ", true),
            ("Crème brûlée", "creme brulee", true),
            ("Crème brûlée", "brûl", true),
            ("naïve", "naive", true),
            ("Ångström", "angstrom", true),
            ("Łódź", "lodz", true),
            ("Straße", "strasse", false),
            ("Straße", "straße", true),
            ("SvelteKit", "kit", true),
            ("Nuxt.js", "t.j", true),
            ("Nuxt.js", "tj", false),
            ("Remix", "x", true),
            ("Astro", "z", false),
            ("a-b", "ab", false),
            ("a-b", "a b", true),
            ("a b", "a-b", true),
            ("C++", "c++", true),
            ("C++", "c+", true),
            ("C#", "c", true),
            ("$100", "100", true),
            ("$100", "$1", true),
            ("e-mail", "email", false),
            ("Œuvre", "oeuvre", false),
            ("Æsir", "aesir", false),
            ("Ølstue", "olstue", true),
            ("Ñandú", "nandu", true),
            ("Çava", "cava", true),
            ("Đorđe", "dorde", true),
            ("Hello, World", "o, w", true),
            ("Hello, World", "ow", false),
            ("İstanbul", "istanbul", true),
            ("ﬁne", "fine", false),
            ("Ǆ", "dž", false),
        ];

        for (label, query, expected) in cases {
            assert_eq!(contains(label, query), expected, "{query:?} in {label:?}");
        }
    }

    proptest! {
        #[test]
        fn combobox_contains_finds_slices_in_any_case_and_accent(
            label in "[a-zA-Zéèñç .,-]{0,16}",
            start in 0usize..16,
            len in 1usize..6,
        ) {
            let chars: Vec<char> = label.chars().collect();
            prop_assert!(contains(&label, ""));

            if start < chars.len() {
                let end = (start + len).min(chars.len());
                let slice: String = chars[start..end].iter().collect();

                prop_assert!(contains(&label, &slice), "{:?} in {:?}", slice, label);
                prop_assert!(contains(&label, &slice.to_uppercase()));

                let unaccented: String = slice
                    .chars()
                    .map(|c| match c {
                        'é' | 'è' => 'e',
                        'ñ' => 'n',
                        'ç' => 'c',
                        c => c,
                    })
                    .collect();
                prop_assert!(contains(&label, &unaccented));
            }

            // A query longer than the label never matches.
            let longer = format!("{label}x");
            prop_assert!(!contains(&label, &longer));
        }
    }
}
