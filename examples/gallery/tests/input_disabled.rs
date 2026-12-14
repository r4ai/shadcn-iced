//! A `shadcn_iced::input` and a `shadcn_iced::textarea` disabled while
//! they have the focus.
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::input::input;

const SIZE: Size = Size::new(400.0, 300.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Code(String),
    Submit,
}

struct App {
    disabled: bool,
    picked: Vec<Message>,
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
            disabled: false,
            picked: Vec::new(),
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn view(disabled: bool) -> Element<'static, Message> {
        input("Email", "")
            .on_input_maybe((!disabled).then_some(Message::Code))
            .on_submit(Message::Submit)
            .into()
    }

    fn interface(&mut self) -> UserInterface<'static, Message, iced::Theme, Renderer> {
        UserInterface::build(
            Self::view(self.disabled),
            SIZE,
            self.cache.take().unwrap(),
            &mut self.renderer,
        )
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

        self.picked.extend(messages);
    }

    fn redraw(&mut self) {
        self.dispatch(Event::Window(window::Event::RedrawRequested(
            iced::time::Instant::now(),
        )));
    }

    fn press(&mut self, key: Named) {
        self.key(Key::Named(key), None);
    }

    fn key(&mut self, key: Key, text: Option<&str>) {
        self.dispatch(Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
            text: text.map(Into::into),
            repeat: false,
        }));
    }

    /// Focuses the input, like Tab, like Tab.
    fn tab(&mut self) {
        let mut interface = self.interface();
        let mut operation: Box<dyn Operation> = Box::new(operation::focusable::focus_next::<()>());

        loop {
            interface.operate(&self.renderer, operation.as_mut());

            match operation.finish() {
                operation::Outcome::Chain(next) => operation = next,
                _ => break,
            }
        }

        self.cache = Some(interface.into_cache());
    }
}

#[test]
fn a_focused_input_takes_the_keys() {
    let mut app = App::new();

    app.tab();
    app.key(Key::Character("a".into()), Some("a"));
    app.press(Named::Enter);

    assert_eq!(app.picked, [Message::Code("a".into()), Message::Submit]);
}

#[test]
fn an_input_disabled_while_focused_loses_the_focus() {
    let mut app = App::new();

    app.tab();
    app.disabled = true;
    app.redraw();
    app.disabled = false;
    app.redraw();
    app.key(Key::Character("a".into()), Some("a"));
    app.press(Named::Enter);

    assert!(app.picked.is_empty(), "{:?}", app.picked);
}

#[test]
fn a_disabled_input_is_out_of_the_focus_order() {
    let mut app = App::new();

    app.disabled = true;
    app.redraw();
    app.tab();
    app.disabled = false;
    app.redraw();
    app.key(Key::Character("a".into()), Some("a"));

    assert!(app.picked.is_empty(), "{:?}", app.picked);
}
