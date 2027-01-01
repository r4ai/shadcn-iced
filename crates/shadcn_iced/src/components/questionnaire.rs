//! A multi-step questionnaire: one question at a time, with choices, an
//! optional freeform answer, progress and navigation.
//!
//! Port of <https://ui.shadcn.com/docs/components/questionnaire>. The
//! questions are data, and the answers live in a [`State`] that you keep in
//! your application and update with the [`Event`]s of the view (the model
//! of [`shadcn_iced_core::primitive::questionnaire`]):
//!
//! ```no_run
//! # use shadcn_iced::questionnaire::{questionnaire, Event, Question, State};
//! # #[derive(Clone)] enum Message { Questionnaire(Event) }
//! # fn view<'a>(questions: &'a [Question], state: &'a State) -> iced::Element<'a, Message> {
//! questionnaire(questions, state, Message::Questionnaire).into()
//! # }
//! # fn update(questions: &[Question], state: &mut State, event: Event) {
//! if state.update(questions, event) {
//!     // Submitted: read `state.answers()`.
//! }
//! # }
//! ```
//!
//! While the focus is within it, the arrows move between the choices (and
//! select radios) and the empty freeform answer, <kbd>Enter</kbd> on a
//! picked answer and <kbd>Ctrl</kbd>+<kbd>Enter</kbd> go to the next question
//! or submit, <kbd>←</kbd> and <kbd>→</kbd> (off the radios) go back and
//! forth, and with [`shortcuts`](Questionnaire::shortcuts) the letters pick
//! the choices.
use super::button::{Variant as ButtonVariant, button};

pub use shadcn_iced_core::primitive::questionnaire::{Choice, Event, Question, State};

use shadcn_iced_core::icon::lucide;
use shadcn_iced_core::primitive::focus::Focus;
use shadcn_iced_core::primitive::roving::Keys as RovingKeys;
use shadcn_iced_core::primitive::typeset::{TABULAR_NUMS, typeset};
use shadcn_iced_core::primitive::{Pressable, Roving, composition};
use shadcn_iced_core::theme::alpha;
use shadcn_iced_core::{Element, font, style, tokens};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::operation::{Focusable, Operation, TextInput};
use iced::advanced::widget::{Id, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::keyboard::{self, key::Named};
use iced::widget::button::Status;
use iced::widget::{Column, Row, container, space, text};
use iced::{
    Alignment, Background, Border, Length, Padding, Rectangle, Size, Theme, Vector, border, mouse,
};

use std::borrow::Cow;
use std::rc::Rc;

/// A questionnaire. See the [module documentation](self).
pub struct Questionnaire<'a, Message> {
    questions: &'a [Question],
    state: Cow<'a, State>,
    on_event: Box<dyn Fn(Event) -> Message + 'a>,
    progress: bool,
    shortcuts: bool,
    submit: String,
    next: String,
}

/// Creates a [`Questionnaire`] showing the current question of `state`,
/// borrowed or owned.
pub fn questionnaire<'a, Message: Clone + 'a>(
    questions: &'a [Question],
    state: impl Into<Cow<'a, State>>,
    on_event: impl Fn(Event) -> Message + 'a,
) -> Questionnaire<'a, Message> {
    Questionnaire {
        questions,
        state: state.into(),
        on_event: Box::new(on_event),
        progress: true,
        shortcuts: false,
        submit: "Submit".to_owned(),
        next: "Next".to_owned(),
    }
}

impl<'a, Message: Clone + 'a> Questionnaire<'a, Message> {
    /// Shows "Question 1 of 3" above the question
    /// (`QuestionnaireProgress`). Defaults to `true`.
    pub fn progress(mut self, progress: bool) -> Self {
        self.progress = progress;
        self
    }

    /// Shows a letter next to each choice (`shortcuts="letters"`).
    pub fn shortcuts(mut self, shortcuts: bool) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    /// Sets the label of the submit button.
    pub fn submit_label(mut self, label: impl Into<String>) -> Self {
        self.submit = label.into();
        self
    }

    /// Sets the label of the next button.
    pub fn next_label(mut self, label: impl Into<String>) -> Self {
        self.next = label.into();
        self
    }
}

/// The style of a choice of an invalid question
/// (`data-invalid:border-destructive`).
pub fn invalid_choice_style(
    theme: &Theme,
    status: Status,
    checked: bool,
) -> iced::widget::button::Style {
    let mut style = choice_style(theme, status, checked);

    if !checked {
        style.border.color = tokens(theme).palette.destructive;
    }

    style
}

/// The style of a choice.
pub fn choice_style(theme: &Theme, status: Status, checked: bool) -> iced::widget::button::Style {
    let t = tokens(theme);
    let p = &t.palette;
    let dark = t.is_dark();
    let hovered = matches!(status, Status::Hovered | Status::Pressed);

    // `border-input dark:bg-input/20 hover:bg-muted/50
    // data-checked:border-primary/40 data-checked:bg-muted`
    let background = if checked {
        Some(p.muted)
    } else if hovered {
        Some(alpha(p.muted, 0.5))
    } else if dark {
        Some(alpha(p.input, 0.2))
    } else {
        None
    };

    iced::widget::button::Style {
        background: background.map(Background::Color),
        text_color: p.foreground,
        border: Border {
            color: if checked {
                alpha(p.primary, 0.4)
            } else {
                p.input
            },
            width: 1.0,
            radius: border::radius(t.radius_lg()),
        },
        ..iced::widget::button::Style::default()
    }
}

/// The radio or checkbox indicator of a choice (`size-4`).
fn indicator<'a, Message: 'a>(checked: bool, multiple: bool) -> Element<'a, Message> {
    let mark: Element<'a, Message> = match (checked, multiple) {
        // `size-3.5`
        (true, true) => lucide::CHECK.sized(14).into(),
        // `bg-primary-foreground size-2 rounded-full`
        (true, false) => container(space().width(8).height(8))
            .style(|theme: &Theme| container::Style {
                background: Some(Background::Color(tokens(theme).palette.primary_foreground)),
                border: border::rounded(f32::MAX),
                ..container::Style::default()
            })
            .into(),
        (false, _) => space().into(),
    };

    container(mark)
        .center(16)
        .style(move |theme: &Theme| {
            let t = tokens(theme);
            let p = &t.palette;

            container::Style {
                background: if checked {
                    Some(Background::Color(p.primary))
                } else if t.is_dark() {
                    Some(Background::Color(alpha(p.input, 0.3)))
                } else {
                    None
                },
                text_color: Some(p.primary_foreground),
                border: Border {
                    color: if checked { p.primary } else { p.input },
                    width: 1.0,
                    radius: border::radius(if multiple { 4.0 } else { f32::MAX }),
                },
                ..container::Style::default()
            }
        })
        .into()
}

/// The letter of a choice (`size-5 rounded-md border font-mono
/// text-[0.625rem] font-medium`).
fn shortcut<'a, Message: 'a>(index: usize) -> Element<'a, Message> {
    let letter = char::from(b'A' + (index % 26) as u8).to_string();

    container(
        text(letter)
            .size(10)
            .font(iced::Font {
                weight: iced::font::Weight::Medium,
                ..font::mono()
            })
            .line_height(1.0),
    )
    .center(20)
    .style(|theme: &Theme| {
        let t = tokens(theme);
        let p = &t.palette;
        container::Style {
            background: Some(Background::Color(p.background)),
            text_color: Some(p.muted_foreground),
            border: style::border(p.input, t.radius_md()),
            ..container::Style::default()
        }
    })
    .into()
}

impl<'a, Message: Clone + 'a> From<Questionnaire<'a, Message>> for Element<'a, Message> {
    fn from(questionnaire: Questionnaire<'a, Message>) -> Self {
        let state = questionnaire.state.as_ref();
        let total = questionnaire.questions.len();
        let index = state.current().min(total.saturating_sub(1));
        let on_event: Rc<dyn Fn(Event) -> Message + 'a> = Rc::from(questionnaire.on_event);

        let Some(question) = questionnaire.questions.get(index) else {
            return space().into();
        };

        let first = index == 0;
        let last = index + 1 >= total;
        let selected = state.selected(index);
        // Among radios, only the picked one, or else the first, is in the
        // tab order.
        let tab_stop = selected.first().copied().unwrap_or(0);
        let multiple = question.multiple;

        // `text-xs font-medium text-muted-foreground tabular-nums`
        let progress = questionnaire.progress.then(|| {
            typeset(format!("Question {} of {total}", index + 1))
                .size(style::text::XS)
                .font(font::medium())
                .feature(TABULAR_NUMS)
                .style(|theme: &Theme| text::Style {
                    color: Some(tokens(theme).palette.muted_foreground),
                })
        });

        // The title is a `legend`, outside of the `gap-4` of the item;
        // `mb-4` without description.
        let title = text(question.title.clone())
            .size(style::text::BASE)
            // `cn-font-heading`
            .font(font::heading(iced::font::Weight::Medium))
            .line_height(1.375);

        let heading = Column::new()
            .push(title)
            .push(question.description.clone().map(|description| {
                text(description)
                    .size(style::text::SM)
                    .line_height(style::text::leading(style::text::SM))
                    .style(|theme: &Theme| text::Style {
                        color: Some(tokens(theme).palette.muted_foreground),
                    })
            }));

        let choices = question.choices.iter().enumerate().map(|(choice, item)| {
            let checked = selected.contains(&choice);
            let has_description = item.description.is_some();
            // `translate-y-[--spacing(0.45)]`, `translate-y-0.5` with a
            // description.
            let nudge = if has_description { 2.0 } else { 1.8 };

            // `leading-snug`
            let label = Column::new()
                .push(
                    text(item.label.clone())
                        .size(style::text::SM)
                        .line_height(1.375),
                )
                .push(item.description.clone().map(|description| {
                    text(description)
                        .size(style::text::SM)
                        .line_height(1.375)
                        .style(|theme: &Theme| text::Style {
                            color: Some(tokens(theme).palette.muted_foreground),
                        })
                }))
                // `gap-0.5`
                .spacing(2)
                .width(Length::Fill);

            let content = Row::new()
                // `min-h-11`: the indicator column is at least 22px tall,
                // within `py-2.5` and the border.
                .push(
                    Column::new()
                        .push(
                            container(indicator(checked, multiple))
                                .padding(Padding::ZERO.top(nudge)),
                        )
                        .push(space().height((44.0 - 2.0 * 11.0 - 16.0 - nudge).max(0.0))),
                )
                .push(label)
                .push(
                    questionnaire
                        .shortcuts
                        .then(|| container(shortcut(choice)).padding(Padding::ZERO.top(nudge))),
                )
                // `gap-2.5`
                .spacing(10)
                .align_y(Alignment::Start);

            let invalid = state.is_invalid();

            // `px-3 py-2.5`, inside the border
            let choice = Pressable::new(container(content).center_y(Length::Shrink))
                .on_press(on_event(Event::Toggle(choice)))
                .tab_stop(multiple || choice == tab_stop)
                .width(Length::Fill)
                .padding([11, 13])
                .focus_style(move |theme, status, focused| {
                    let mut style = if invalid {
                        invalid_choice_style(theme, status, checked)
                    } else {
                        choice_style(theme, status, checked)
                    };

                    // `has-[>input:focus-visible]:border-ring`
                    if focused {
                        style.border.color = tokens(theme).palette.ring;
                    }

                    style
                });

            // The choice is the label of its input, which takes the focus:
            // `has-[>input:focus-visible]:ring-3 ring-ring/50`.
            Element::from(super::button::focus_ring(choice, |t| t.radius_lg()))
        });

        let input = question.input.as_ref().map(|placeholder| {
            super::input::input(placeholder, state.input(index))
                .on_input({
                    let on_event = on_event.clone();
                    move |value| on_event(Event::Input(value))
                })
                .invalid(state.is_invalid())
        });

        // `gap-2`
        let choices = Column::with_children(choices)
            .push(input)
            .spacing(8)
            .width(Length::Fill);

        // The choices are native radios or checkboxes: the arrow keys move
        // between radios and select them, as a single tab stop, and
        // <kbd>↑</kbd> and <kbd>↓</kbd> move between checkboxes.
        let choices = Roving::new(choices)
            .keys(if multiple {
                RovingKeys::Vertical
            } else {
                RovingKeys::Both
            })
            .home_end(false)
            .activate_on_focus(!multiple)
            .single_tab_stop(!multiple);

        // `mt-2 text-sm text-destructive`
        let error = state.is_invalid().then(|| {
            container(
                text(if question.required {
                    "Choose an answer to continue."
                } else {
                    "Choose an answer or skip this question."
                })
                .size(style::text::SM)
                .line_height(style::text::leading(style::text::SM))
                .style(|theme: &Theme| text::Style {
                    color: Some(tokens(theme).palette.destructive),
                }),
            )
            .padding(Padding::ZERO.top(8))
        });

        let item = Column::new()
            .push(heading)
            .push(choices)
            .push(error)
            .spacing(16)
            .width(Length::Fill);

        // `grid-cols-[minmax(0,1fr)_auto_auto] gap-2 sm:min-h-8`
        let actions = Row::new()
            .push((total > 1 && !first).then(|| {
                button("Previous")
                    .variant(ButtonVariant::Outline)
                    .on_press(on_event(Event::Previous))
            }))
            .push(space::horizontal())
            .push((!question.required).then(|| {
                button("Skip")
                    .variant(ButtonVariant::Outline)
                    .on_press(on_event(Event::Skip))
            }))
            .push(if last {
                button(questionnaire.submit.clone()).on_press(on_event(Event::Submit))
            } else {
                button(questionnaire.next.clone()).on_press(on_event(Event::Next))
            })
            .spacing(8)
            .height(32)
            .align_y(Alignment::Center);

        // `gap-4`
        Element::new(KeyHandler {
            content: Column::new()
                .push(progress)
                .push(item)
                .push(actions)
                .spacing(16)
                .width(Length::Fill)
                .into(),
            choices: (0..question.choices.len())
                .map(|choice| (selected.contains(&choice), on_event(Event::Toggle(choice))))
                .collect(),
            multiple,
            input: question.input.is_some(),
            filled: !state.input(index).trim().is_empty(),
            letters: questionnaire.shortcuts,
            submit: on_event(Event::Submit),
            previous: (!first).then(|| on_event(Event::Previous)),
            next: (!last && state.is_answered(index, question)).then(|| on_event(Event::Next)),
        })
    }
}

/// The index of the choice of a letter: `a` or `A` picks the first one.
fn letter_index(key: &str) -> Option<usize> {
    match key.to_ascii_uppercase().as_bytes() {
        [letter @ b'A'..=b'Z'] => Some(usize::from(letter - b'A')),
        _ => None,
    }
}

/// Handles the keys of a questionnaire while the focus is within it
/// (`onKeyDown` of `Questionnaire.Root`).
struct KeyHandler<'a, Message> {
    content: Element<'a, Message>,
    /// Whether each choice is checked, and the message toggling it.
    choices: Vec<(bool, Message)>,
    multiple: bool,
    /// Whether there is a freeform answer, after the choices.
    input: bool,
    /// Whether the freeform answer is filled.
    filled: bool,
    letters: bool,
    submit: Message,
    previous: Option<Message>,
    /// Once the question is answered.
    next: Option<Message>,
}

/// A control of a questionnaire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Control {
    /// A choice, or a button after them.
    Button(usize),
    /// The freeform answer.
    Input,
}

impl<Message> KeyHandler<'_, Message> {
    /// Calls `f` with every control, in order.
    fn for_each_control(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        f: impl FnMut(Control, &mut dyn Focusable) + Send,
    ) {
        struct Controls<F> {
            index: usize,
            /// The bounds of the text input about to be reported as focusable.
            input: Option<Rectangle>,
            f: F,
        }

        impl<F: FnMut(Control, &mut dyn Focusable) + Send> Operation for Controls<F> {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }

            fn text_input(&mut self, _: Option<&Id>, bounds: Rectangle, _: &mut dyn TextInput) {
                self.input = Some(bounds);
            }

            fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
                if self.input.take() == Some(bounds) {
                    (self.f)(Control::Input, state);
                }
            }

            fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn std::any::Any) {
                if let Some(focus) = state.downcast_mut::<Focus>() {
                    (self.f)(Control::Button(self.index), focus);
                    self.index += 1;
                }
            }
        }

        self.content.as_widget_mut().operate(
            tree,
            layout,
            renderer,
            &mut Controls {
                index: 0,
                input: None,
                f,
            },
        );
    }

    /// The focused control.
    fn focused(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
    ) -> Option<Control> {
        let mut focused = None;

        self.for_each_control(tree, layout, renderer, |control, state| {
            if state.is_focused() {
                focused = Some(control);
            }
        });

        focused
    }

    /// Focuses `target`, and unfocuses the other controls.
    fn focus(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        target: Control,
    ) {
        self.for_each_control(tree, layout, renderer, |control, state| {
            if control == target {
                state.focus();
            } else {
                state.unfocus();
            }
        });
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for KeyHandler<'_, Message> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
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
        let key = match event {
            iced::Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            }) if !shell.is_event_captured() && !composition::is_composing() => {
                Some((key, *modifiers, *repeat))
            }
            _ => None,
        };
        let choices = self.choices.len();

        // Before the controls see it, <kbd>Enter</kbd> goes to the next
        // question (or submits) from an answer instead of pressing it.
        if let Some((keyboard::Key::Named(Named::Enter), modifiers, repeat)) = key
            && !modifiers.alt()
            && !modifiers.shift()
        {
            let focused = self.focused(tree, layout, renderer);

            let submit = if modifiers.control() || modifiers.logo() {
                Some(focused.is_some())
            } else {
                match focused {
                    Some(Control::Button(index)) => self.choices.get(index).map(|choice| choice.0),
                    Some(Control::Input) => Some(self.filled),
                    None => None,
                }
            };

            if let Some(submit) = submit {
                if submit && !repeat {
                    shell.publish(self.submit.clone());
                }

                shell.capture_event();
                return;
            }
        }

        // <kbd>↑</kbd> and <kbd>↓</kbd> move through the answers, the
        // freeform one included, around (`moveAnswerFocus`): from the
        // choice next to it to the input, and from an empty input to the
        // first or last choice, which a radio selects. Between radios, the
        // arrows are theirs.
        if let Some((
            keyboard::Key::Named(arrow @ (Named::ArrowUp | Named::ArrowDown)),
            modifiers,
            _,
        )) = key
            && self.input
            && choices > 0
            && !modifiers.control()
            && !modifiers.alt()
            && !modifiers.logo()
        {
            let (first, last) = if *arrow == Named::ArrowDown {
                (0, choices - 1)
            } else {
                (choices - 1, 0)
            };

            let target = match self.focused(tree, layout, renderer) {
                Some(Control::Button(index)) if index == last => Some(Control::Input),
                Some(Control::Input) if !self.filled => Some(Control::Button(first)),
                _ => None,
            };

            if let Some(target) = target {
                self.focus(tree, layout, renderer, target);

                if target != Control::Input && !self.multiple {
                    shell.publish(self.choices[first].1.clone());
                }

                shell.capture_event();
                shell.request_redraw();
                return;
            }
        }

        self.content.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );

        let Some((key, modifiers, repeat)) = key else {
            return;
        };

        if shell.is_event_captured() || modifiers.control() || modifiers.alt() || modifiers.logo() {
            return;
        }

        let Some(Control::Button(focused)) = self.focused(tree, layout, renderer) else {
            return;
        };

        match key.as_ref() {
            // The arrows of a radio already moved the focus.
            keyboard::Key::Named(arrow @ (Named::ArrowLeft | Named::ArrowRight))
                if self.multiple || focused >= choices =>
            {
                let message = if arrow == Named::ArrowLeft {
                    &self.previous
                } else {
                    &self.next
                };

                if let Some(message) = message
                    && !repeat
                {
                    shell.publish(message.clone());
                }

                shell.capture_event();
            }
            keyboard::Key::Character(c) if self.letters => {
                let Some(index) = letter_index(c).filter(|index| *index < choices) else {
                    return;
                };

                if !repeat {
                    self.focus(tree, layout, renderer, Control::Button(index));
                    shell.publish(self.choices[index].1.clone());
                }

                shell.capture_event();
                shell.request_redraw();
            }
            _ => {}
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
        self.content
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}
