//! The focus of the trigger of a controlled disclosure
//! (`shadcn_iced::collapsible`), across rebuilds of the view.
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Size, mouse, window};
use iced_test::core::widget::operation::{self, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::collapsible::collapsible;

const SIZE: Size = Size::new(400.0, 300.0);

#[derive(Debug, Clone)]
enum Message {
    Toggled(bool),
}

/// A collapsible whose state lives in the application, which accepts the
/// toggles or not.
struct App {
    open: bool,
    accept: bool,
    toggles: Vec<bool>,
    renderer: Renderer,
    cache: Option<Cache>,
}

impl App {
    fn new(accept: bool) -> Self {
        shadcn_iced::animation::set_enabled(false);

        let renderer = Renderer::new(iced::advanced::renderer::Settings {
            font: shadcn_iced::font::sans(),
            text_size: iced::Pixels(16.0),
            ..Default::default()
        });

        Self {
            open: false,
            accept,
            toggles: Vec::new(),
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn view(open: bool) -> Element<'static, Message> {
        collapsible("Repositories", iced::widget::text("@radix-ui/primitives"))
            .open(open)
            .on_toggle(Message::Toggled)
            .into()
    }

    fn dispatch(&mut self, event: Event) {
        let mut messages = Vec::new();
        let mut interface = UserInterface::build(
            Self::view(self.open),
            SIZE,
            self.cache.take().unwrap(),
            &mut self.renderer,
        );

        for event in [
            event,
            Event::Window(window::Event::RedrawRequested(iced::time::Instant::now())),
        ] {
            let mut bus = iced::advanced::shell::Bus::new();
            let _ = interface.update(
                &iced::window::Headless,
                &iced::advanced::shell::Waker::noop(),
                &[event],
                mouse::Cursor::Unavailable,
                &mut self.renderer,
                &mut bus,
            );
            for (message, _) in bus.drain() {
                messages.push(message);
            }
        }

        self.cache = Some(interface.into_cache());

        for Message::Toggled(open) in messages {
            self.toggles.push(open);

            if self.accept {
                self.open = open;
            }
        }
    }

    fn key(&mut self, key: Named, pressed: bool) {
        let key = Key::Named(key);
        let physical =
            keyboard::key::Physical::Unidentified(keyboard::key::NativeCode::Unidentified);

        self.dispatch(Event::Keyboard(if pressed {
            keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: physical,
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::default(),
                text: None,
                repeat: false,
            }
        } else {
            keyboard::Event::KeyReleased {
                key: key.clone(),
                modified_key: key,
                physical_key: physical,
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::default(),
            }
        }));
    }

    /// Focuses the next control, like Tab in an application.
    fn focus_next(&mut self) {
        let mut interface = UserInterface::build(
            Self::view(self.open),
            SIZE,
            self.cache.take().unwrap(),
            &mut self.renderer,
        );
        let mut operation: Box<dyn Operation> = Box::new(operation::focusable::focus_next::<()>());

        // Like the runtime, until the operation is over.
        loop {
            interface.operate(&self.renderer, operation.as_mut());

            match operation.finish() {
                operation::Outcome::Chain(next) => operation = next,
                _ => break,
            }
        }

        self.cache = Some(interface.into_cache());
    }

    fn tap(&mut self, key: Named) {
        self.key(key, true);
        self.key(key, false);
    }
}

#[test]
fn the_trigger_keeps_the_focus_when_a_toggle_is_refused() {
    let mut app = App::new(false);

    app.focus_next();
    app.tap(Named::Enter);
    app.tap(Named::Enter);
    app.tap(Named::Space);

    assert_eq!(app.toggles, [true, true, true]);
}

#[test]
fn the_focus_moves_to_the_other_trigger_when_a_toggle_is_accepted() {
    let mut app = App::new(true);

    app.focus_next();
    app.tap(Named::Enter);
    app.tap(Named::Enter);
    app.tap(Named::Space);

    assert_eq!(app.toggles, [true, false, true]);
}
