//! A `shadcn_iced::native_select` disabled while it has the focus.
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::native_select::native_select;

const SIZE: Size = Size::new(400.0, 300.0);
const FRUITS: [&str; 3] = ["Apple", "Banana", "Cherry"];

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Select(&'static str),
}

struct App {
    disabled: bool,
    picked: Vec<&'static str>,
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
        native_select(&FRUITS[..], Some("Apple"), Message::Select)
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

    /// Focuses the select, like Tab.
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
fn the_arrows_pick_an_option_of_a_focused_select() {
    let mut app = App::new();

    app.tab();
    app.press(Named::ArrowDown);

    assert_eq!(app.picked, ["Banana"]);
}

#[test]
fn a_select_disabled_while_focused_loses_the_focus() {
    let mut app = App::new();

    app.tab();
    app.disabled = true;
    app.redraw();
    app.disabled = false;
    app.redraw();
    app.press(Named::ArrowDown);

    assert!(app.picked.is_empty());
}
