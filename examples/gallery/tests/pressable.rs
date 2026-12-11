//! A `shadcn_iced::core::primitive::pressable` disabled while it has the focus.
use std::cell::Cell;
use std::rc::Rc;

use iced::keyboard::{self, Key, key::Named};
use iced::widget::button;
use iced::{Element, Event, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::{Headless, Style};
use iced_test::core::widget::operation::{self, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::core::primitive::pressable::pressable;

const SIZE: Size = Size::new(400.0, 300.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Select(&'static str),
}

struct App {
    disabled: bool,
    picked: Vec<&'static str>,
    ring: Rc<Cell<bool>>,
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
            ring: Rc::new(Cell::new(false)),
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn view(disabled: bool, ring: Rc<Cell<bool>>) -> Element<'static, Message> {
        pressable(iced::widget::text("Press"))
            .on_press(Message::Select("pressed"))
            .focusable(true)
            .disabled(disabled)
            .focus_style(move |_theme, _status, focused| {
                ring.set(focused);
                button::Style::default()
            })
            .into()
    }

    fn interface(&mut self) -> UserInterface<'static, Message, iced::Theme, Renderer> {
        UserInterface::build(
            Self::view(self.disabled, self.ring.clone()),
            SIZE,
            self.cache.take().unwrap(),
            &mut self.renderer,
        )
    }

    /// Draws the interface, and tells whether the focus ring was drawn.
    fn ring_drawn(&mut self) -> bool {
        let mut interface = self.interface();
        self.ring.set(false);
        interface.draw(
            &mut self.renderer,
            &iced::Theme::Light,
            &Style::default(),
            mouse::Cursor::Unavailable,
        );
        self.cache = Some(interface.into_cache());
        self.ring.get()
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

        for Message::Select(value) in messages {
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

    /// Focuses the pressable, like Tab.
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
fn a_focused_pressable_shows_its_ring() {
    let mut app = App::new();

    app.tab();
    app.press(Named::Shift);

    assert!(app.ring_drawn());
}

#[test]
fn a_pressable_disabled_while_focused_hides_its_ring() {
    let mut app = App::new();

    app.tab();
    app.press(Named::Shift);
    app.disabled = true;

    assert!(!app.ring_drawn());
}

#[test]
fn a_pressable_disabled_while_focused_loses_the_focus() {
    let mut app = App::new();

    app.tab();
    app.disabled = true;
    app.redraw();
    app.disabled = false;
    app.redraw();
    app.press(Named::Enter);

    assert!(app.picked.is_empty());
}
