//! A `shadcn_iced::slider` disabled while one of its thumbs has the focus.
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::slider::slider;

const SIZE: Size = Size::new(400.0, 300.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Change(f32),
}

struct App {
    disabled: bool,
    picked: Vec<f32>,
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
        slider(0.0..=100.0, 50.0, Message::Change)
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

        for Message::Change(value) in messages {
            self.picked.push(value);
        }
    }

    fn redraw(&mut self) {
        self.dispatch(Event::Window(window::Event::RedrawRequested(
            iced::time::Instant::now(),
        )));
    }

    fn press(&mut self, key: Named) {
        self.dispatch(Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key),
            modified_key: Key::Named(key),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
            text: None,
            repeat: false,
        }));
    }

    /// Focuses the thumb, like Tab.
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
fn the_arrows_move_a_focused_thumb() {
    let mut app = App::new();

    app.tab();
    app.press(Named::ArrowRight);

    assert_eq!(app.picked, [51.0]);
}

#[test]
fn a_slider_disabled_while_focused_loses_the_focus() {
    let mut app = App::new();

    app.tab();
    app.disabled = true;
    app.redraw();
    app.disabled = false;
    app.redraw();
    app.press(Named::ArrowRight);

    assert!(app.picked.is_empty());
}
