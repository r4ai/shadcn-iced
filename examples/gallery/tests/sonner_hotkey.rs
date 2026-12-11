//! The hotkey of `shadcn_iced::sonner` moves the focus to the toasts: the
//! page gives it up, so that one control shows the focus.
use iced::keyboard::{self, Key, key::Named};
use iced::widget::Id;
use iced::{Element, Event, Rectangle, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Focusable, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::button::button;
use shadcn_iced::sonner;

const SIZE: Size = Size::new(800.0, 600.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Page,
    Undo,
    Dismiss(u64),
}

struct App {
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
            messages: Vec::new(),
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn interface(&mut self) -> UserInterface<'static, Message, iced::Theme, Renderer> {
        let toasts = [sonner::Toast::new(1, "Saved").action("Undo", Message::Undo)];
        let view: Element<'static, Message> = sonner::toaster(
            button("Page").on_press(Message::Page),
            &toasts,
            Message::Dismiss,
        )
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
}

#[test]
fn the_hotkey_takes_the_focus_from_the_page() {
    let mut app = App::new();

    app.tab();
    let page = app.focused();
    assert_eq!(page.len(), 1, "Tab focuses the page");

    // Like sonner, the hotkey focuses the list of the toasts, then Tab the
    // toast itself, then its button.
    app.press(Key::Character("t".into()), keyboard::Modifiers::ALT);
    let list = app.focused();
    assert_eq!(list.len(), 1, "the list is focused: {list:?}");
    assert_ne!(list, page, "the focus moved to the toasts");

    app.press(Key::Named(Named::Tab), keyboard::Modifiers::default());
    let toast = app.focused();
    assert_eq!(toast.len(), 1, "the toast is focused: {toast:?}");

    // Enter on the toast itself does nothing.
    app.press(Key::Named(Named::Enter), keyboard::Modifiers::default());
    assert_eq!(app.messages.first(), None);

    app.press(Key::Named(Named::Tab), keyboard::Modifiers::default());
    let button = app.focused();
    assert_eq!(button.len(), 1, "the button is focused: {button:?}");
    assert!(
        toast[0].contains(button[0].center()),
        "{button:?} in {toast:?}"
    );

    app.press(Key::Named(Named::Enter), keyboard::Modifiers::default());
    assert_eq!(app.messages.first(), Some(&Message::Undo));
}
