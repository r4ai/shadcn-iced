//! The content of a `shadcn_iced::code_block` is a stop of the Tab order
//! (`tabIndex={0}`), after its floating actions, which come first in the
//! DOM.
use iced::keyboard::{self, Key, key::Named};
use iced::widget::Id;
use iced::{Element, Event, Rectangle, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Focusable, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::code_block::code_block;

const SIZE: Size = Size::new(480.0, 200.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Copy,
}

struct App {
    floating: bool,
    messages: Vec<Message>,
    renderer: Renderer,
    cache: Option<Cache>,
}

impl App {
    fn new(floating: bool) -> Self {
        shadcn_iced::animation::set_enabled(false);

        let renderer = iced::futures::executor::block_on(Renderer::new(
            shadcn_iced::font::sans(),
            iced::Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("a headless renderer");

        Self {
            floating,
            messages: Vec::new(),
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn interface(&mut self) -> UserInterface<'static, Message, iced::Theme, Renderer> {
        let view: Element<'static, Message> = code_block("pnpm add ai")
            .copy_button(Message::Copy, false)
            .floating_actions(self.floating)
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

        self.messages.extend(messages);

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

    /// The bounds of the focused widgets.
    fn focused(&mut self) -> Vec<Rectangle> {
        struct Find(Vec<Rectangle>);

        impl Operation for Find {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }

            fn focusable(
                &mut self,
                _id: Option<&Id>,
                bounds: Rectangle,
                state: &mut dyn Focusable,
            ) {
                if state.is_focused() {
                    self.0.push(bounds);
                }
            }
        }

        let mut find = Find(Vec::new());
        let mut interface = self.interface();
        interface.operate(&self.renderer, &mut find);
        self.cache = Some(interface.into_cache());

        find.0
    }

    fn shift_tab(&mut self) {
        self.press(Key::Named(Named::Tab), keyboard::Modifiers::SHIFT);
        self.operate(operation::focusable::focus_previous::<()>());
    }
}

#[test]
fn the_content_is_a_tab_stop_after_the_floating_actions() {
    for floating in [true, false] {
        let mut app = App::new(floating);

        app.tab();
        let focused = app.focused();
        assert_eq!(focused.len(), 1, "the copy button");
        assert!(focused[0].width < 40.0, "{focused:?}");

        app.tab();
        let focused = app.focused();
        assert_eq!(focused.len(), 1, "the content");
        assert!(focused[0].width > 400.0, "{focused:?}");

        app.shift_tab();
        let focused = app.focused();
        assert_eq!(focused.len(), 1, "the copy button again");
        assert!(focused[0].width < 40.0, "{focused:?}");

        // Enter presses the button, not the content.
        app.press(Key::Named(Named::Enter), keyboard::Modifiers::default());
        assert_eq!(app.messages, [Message::Copy]);
    }
}
