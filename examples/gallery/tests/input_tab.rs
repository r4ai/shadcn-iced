//! Like the `<input>` of browsers, a `shadcn_iced::input` focused with Tab
//! selects its text, which typing then replaces.
use iced::keyboard::{self, Key, key::Named};
use iced::widget::column;
use iced::{Element, Event, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::button::button;
use shadcn_iced::input::input;

const SIZE: Size = Size::new(480.0, 200.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Before,
    Changed(String),
}

struct App {
    value: String,
    messages: Vec<Message>,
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
            value: "hello".to_owned(),
            messages: Vec::new(),
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn interface(&mut self) -> UserInterface<'static, Message, iced::Theme, Renderer> {
        let view: Element<'static, Message> = column![
            button("Before").on_press(Message::Before),
            input("Name", &self.value).on_input(Message::Changed),
        ]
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

        for message in &messages {
            if let Message::Changed(value) = message {
                self.value.clone_from(value);
            }
        }

        self.messages.extend(messages);

        // Rebuilt with the new state, like the runtime after an update.
        let interface = self.interface();
        self.cache = Some(interface.into_cache());
    }

    fn type_text(&mut self, text: &str) {
        let key = Key::Character(text.into());
        let physical =
            keyboard::key::Physical::Unidentified(keyboard::key::NativeCode::Unidentified);

        self.dispatch(Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: physical,
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
            text: Some(text.into()),
            repeat: false,
        }));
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
}

#[test]
fn tab_selects_the_text_of_the_input_it_focuses() {
    let mut app = App::new();

    app.tab();
    app.tab();
    app.type_text("x");

    assert_eq!(app.value, "x");
}

#[test]
fn shift_tab_selects_the_text_of_the_input_it_focuses() {
    let mut app = App::new();

    app.tab();
    app.tab();
    app.type_text("x");
    app.press(Key::Named(Named::Tab), keyboard::Modifiers::SHIFT);
    app.operate(operation::focusable::focus_previous::<()>());
    app.press(Key::Named(Named::Tab), keyboard::Modifiers::default());
    app.operate(operation::focusable::focus_next::<()>());
    app.type_text("y");

    assert_eq!(app.value, "y");
}

#[test]
fn typing_after_the_tab_does_not_select_again() {
    let mut app = App::new();

    app.tab();
    app.tab();
    app.type_text("x");
    // Moving the caret with a key, then typing, appends.
    app.press(Key::Named(Named::End), keyboard::Modifiers::default());
    app.type_text("y");

    assert_eq!(app.value, "xy");
}
