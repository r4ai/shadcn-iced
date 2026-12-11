//! A `shadcn_iced::input_otp` disabled while it has the focus, and edited
//! with the arrows like input-otp: a slot moved to is selected, and the
//! next character replaces it. Its caret blinks anew, visible, in each
//! slot it moves to.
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
    code: String,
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
            code: "123456".to_owned(),
            disabled: false,
            picked: Vec::new(),
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn view(code: &str, disabled: bool) -> Element<'static, Message> {
        input_otp(6, code, Message::Code)
            .on_submit(Message::Submit)
            .disabled(disabled)
            .into()
    }

    fn interface(&mut self) -> UserInterface<'static, Message, iced::Theme, Renderer> {
        UserInterface::build(
            Self::view(&self.code.clone(), self.disabled),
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

        for message in &messages {
            if let Message::Code(code) = message {
                self.code = code.clone();
            }
        }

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

#[test]
fn the_arrows_select_a_slot_that_the_next_character_replaces() {
    let mut app = App::new();
    app.code = "12".to_owned();

    app.tab();
    app.press(Named::ArrowLeft);
    app.key(Key::Character("9".into()), Some("9"));
    assert_eq!(app.code, "19", "the second slot is replaced");

    // Back from the end, then back again from the selected slot.
    app.press(Named::ArrowLeft);
    app.press(Named::ArrowLeft);
    app.key(Key::Character("7".into()), Some("7"));
    assert_eq!(app.code, "79", "the first slot is replaced");
}

/// Draws a bare `Otp` recording whether the caret was drawn.
fn caret_drawn(code: &str, keys: &[Named], wait: std::time::Duration) -> bool {
    use iced_test::core::renderer::Style;
    use shadcn_iced::core::primitive::otp::{Otp, Status};
    use std::cell::Cell;
    use std::rc::Rc;

    let mut app = App::new();
    app.code = code.to_owned();
    let caret = Rc::new(Cell::new(false));

    let view = |code: &str, caret: Rc<Cell<bool>>| -> Element<'static, Message> {
        Otp::new(6, code, Message::Code)
            .draw(move |_, _, _, status: Status| caret.set(status.caret))
            .into()
    };
    let update = |app: &mut App, event: Event| {
        let mut interface = UserInterface::build(
            view(&app.code, caret.clone()),
            SIZE,
            app.cache.take().unwrap(),
            &mut app.renderer,
        );
        let mut messages = Vec::new();
        for event in [
            event,
            Event::Window(window::Event::RedrawRequested(iced::time::Instant::now())),
        ] {
            let _ = interface.update(
                &[event],
                mouse::Cursor::Unavailable,
                &mut app.renderer,
                &mut clipboard::Null,
                &mut messages,
            );
        }
        app.cache = Some(interface.into_cache());
        for message in messages {
            if let Message::Code(code) = message {
                app.code = code;
            }
        }
    };

    let mut interface = UserInterface::build(
        view(&app.code, caret.clone()),
        SIZE,
        app.cache.take().unwrap(),
        &mut app.renderer,
    );
    let mut operation: Box<dyn Operation> = Box::new(operation::focusable::focus_next::<()>());
    loop {
        interface.operate(&app.renderer, operation.as_mut());
        match operation.finish() {
            operation::Outcome::Chain(next) => operation = next,
            _ => break,
        }
    }
    app.cache = Some(interface.into_cache());
    update(
        &mut app,
        Event::Window(window::Event::RedrawRequested(iced::time::Instant::now())),
    );

    std::thread::sleep(wait);

    for key in keys {
        let key = Key::Named(*key);
        update(
            &mut app,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::default(),
                text: None,
                repeat: false,
            }),
        );
    }

    let mut interface = UserInterface::build(
        view(&app.code, caret.clone()),
        SIZE,
        app.cache.take().unwrap(),
        &mut app.renderer,
    );
    interface.draw(
        &mut app.renderer,
        &iced::Theme::Light,
        &Style::default(),
        mouse::Cursor::Unavailable,
    );
    caret.get()
}

#[test]
fn the_caret_blinks_anew_in_the_slot_it_moves_to() {
    let half_a_blink = std::time::Duration::from_millis(750);

    // Off by now, half a blink after the focus, where it stays...
    assert!(!caret_drawn("12", &[], half_a_blink));
    // ...but on again once it moves to another slot.
    assert!(caret_drawn(
        "12",
        &[Named::ArrowLeft, Named::End],
        half_a_blink
    ));
}
