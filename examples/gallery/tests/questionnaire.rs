//! The keys of a `shadcn_iced::questionnaire` (`onKeyDown` of
//! `Questionnaire.Root`): the arrows move between radios and select them,
//! the letters pick a choice and Enter on a picked answer goes on.
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::questionnaire::{Event as QEvent, Question, State, questionnaire};

const SIZE: Size = Size::new(640.0, 560.0);

#[derive(Debug, Clone, PartialEq)]
struct Message(QEvent);

struct App {
    questions: Vec<Question>,
    state: State,
    renderer: Renderer,
    cache: Option<Cache>,
}

impl App {
    fn new() -> Self {
        shadcn_iced::animation::set_enabled(false);

        let renderer = iced::futures::executor::block_on(Renderer::new(
            shadcn_iced::font::sans(),
            iced::Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("a headless renderer");

        Self {
            questions: vec![
                Question::new("One")
                    .choice("A")
                    .choice("B")
                    .choice("C")
                    .input("Other")
                    .required(true),
                Question::new("Two").choice("D").choice("E").multiple(true),
                Question::new("Three").choice("F").required(true),
            ],
            state: State::new(),
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn interface(&mut self) -> UserInterface<'static, Message, iced::Theme, Renderer> {
        // Owned, to build a `'static` interface.
        let questions: &'static [Question] = Box::leak(self.questions.clone().into_boxed_slice());
        let view: Element<'static, Message> = questionnaire(questions, self.state.clone(), Message)
            .shortcuts(true)
            .into();

        UserInterface::build(view, SIZE, self.cache.take().unwrap(), &mut self.renderer)
    }

    fn dispatch(&mut self, event: Event) {
        let mut messages = Vec::new();
        let mut interface = self.interface();

        for event in [
            event,
            Event::Window(window::Event::RedrawRequested(iced::time::Instant::now())),
        ] {
            let _ = interface.update(
                &[event],
                mouse::Cursor::Unavailable,
                &mut self.renderer,
                &mut clipboard::Null,
                &mut messages,
            );
        }

        self.cache = Some(interface.into_cache());

        for Message(event) in messages {
            self.state.update(&self.questions, event);
        }

        // Rebuilt with the new state, like the runtime after an update.
        let interface = self.interface();
        self.cache = Some(interface.into_cache());
    }

    fn press(&mut self, key: Key, modifiers: keyboard::Modifiers) {
        let physical =
            keyboard::key::Physical::Unidentified(keyboard::key::NativeCode::Unidentified);

        self.dispatch(Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: physical,
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        }));
        self.dispatch(Event::Keyboard(keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key,
            physical_key: physical,
            location: keyboard::Location::Standard,
            modifiers,
        }));
    }

    fn operate(&mut self, operation: impl Operation + 'static) {
        let mut interface = self.interface();
        let mut operation: Box<dyn Operation> = Box::new(operation);

        loop {
            interface.operate(&self.renderer, operation.as_mut());

            match operation.finish() {
                operation::Outcome::Chain(next) => operation = next,
                _ => break,
            }
        }

        self.cache = Some(interface.into_cache());
    }

    fn tab(&mut self) {
        self.press(Key::Named(Named::Tab), keyboard::Modifiers::default());
        self.operate(operation::focusable::focus_next::<()>());
    }

    fn key(&mut self, key: Key) {
        self.press(key, keyboard::Modifiers::default());
    }
}

#[test]
fn arrows_select_radios_and_enter_goes_on_from_a_picked_choice() {
    let mut app = App::new();

    app.tab();
    // Enter on a choice that is not picked does nothing.
    app.key(Key::Named(Named::Enter));
    assert_eq!(app.state.current(), 0);
    assert!(app.state.selected(0).is_empty());

    app.key(Key::Named(Named::ArrowDown));
    assert_eq!(app.state.selected(0), [1]);
    app.key(Key::Named(Named::ArrowUp));
    assert_eq!(app.state.selected(0), [0]);

    // A letter picks its choice.
    app.key(Key::Character("c".into()));
    assert_eq!(app.state.selected(0), [2]);
    app.key(Key::Character("a".into()));
    assert_eq!(app.state.selected(0), [0]);

    app.key(Key::Named(Named::Enter));
    assert_eq!(app.state.current(), 1);
}

#[test]
fn letters_toggle_checkboxes_and_left_goes_back() {
    let mut app = App::new();

    app.tab();
    app.key(Key::Character("b".into()));
    app.key(Key::Named(Named::Enter));
    assert_eq!(app.state.current(), 1);

    app.tab();
    app.key(Key::Character("b".into()));
    assert_eq!(app.state.selected(1), [1]);
    app.key(Key::Character("B".into()));
    assert!(app.state.selected(1).is_empty(), "toggled off");

    // The arrows only move the focus between checkboxes.
    app.key(Key::Named(Named::ArrowDown));
    assert!(app.state.selected(1).is_empty());

    // Unanswered: Right stays, Left goes back.
    app.key(Key::Named(Named::ArrowRight));
    assert_eq!(app.state.current(), 1);
    app.key(Key::Named(Named::ArrowLeft));
    assert_eq!(app.state.current(), 0);
}

#[test]
fn ctrl_enter_submits_the_question() {
    let mut app = App::new();

    app.tab();
    app.press(Key::Named(Named::Enter), keyboard::Modifiers::CTRL);
    assert!(app.state.is_invalid(), "required and unanswered");
    app.key(Key::Named(Named::Space));
    app.press(Key::Named(Named::Enter), keyboard::Modifiers::CTRL);
    assert_eq!(app.state.current(), 1);
}

#[test]
fn the_arrows_go_around_through_the_freeform_answer() {
    let mut app = App::new();

    app.tab();
    app.key(Key::Named(Named::ArrowDown));
    assert_eq!(app.state.selected(0), [1]);

    // Up from the first radio reaches the input, after the last one.
    app.key(Key::Named(Named::ArrowUp));
    app.key(Key::Named(Named::ArrowUp));
    assert_eq!(app.state.selected(0), [0], "the input selects nothing");

    // A letter typed in the input picks no choice.
    app.key(Key::Character("b".into()));
    assert_eq!(app.state.selected(0), [0]);

    // Up from the empty input: the last choice, which the radio selects.
    app.key(Key::Named(Named::ArrowUp));
    assert_eq!(app.state.selected(0), [2]);

    // Down from the last choice: the input, then the first choice.
    app.key(Key::Named(Named::ArrowDown));
    assert_eq!(app.state.selected(0), [2]);
    app.key(Key::Named(Named::ArrowDown));
    assert_eq!(app.state.selected(0), [0]);
}
