//! A `shadcn_iced::input_otp` disabled while it has the focus.
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::input_otp::input_otp;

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
        input_otp(6, "123456", Message::Code)
            .on_submit(Message::Submit)
            .disabled(disabled)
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

    /// Focuses the input, like Tab.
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
fn enter_submits_a_focused_complete_input() {
    let mut app = App::new();

    app.tab();
    app.press(Named::Enter);

    assert_eq!(app.picked, [Message::Submit]);
}

#[test]
fn an_input_disabled_while_focused_loses_the_focus() {
    let mut app = App::new();

    app.tab();
    app.disabled = true;
    app.redraw();
    app.press(Named::Enter);
    app.disabled = false;
    app.redraw();
    app.press(Named::Enter);

    assert!(app.picked.is_empty());
}
