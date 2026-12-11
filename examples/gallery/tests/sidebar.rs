//! A `shadcn_iced::sidebar` collapsed and expanded with Ctrl+B while one of
//! its buttons has the focus: the button keeps it, like a `button` of the
//! DOM that stays in place.
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{Id, text};
use iced::{Element, Event, Rectangle, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Focusable, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::sidebar::{group, item, layout, sidebar};

const SIZE: Size = Size::new(800.0, 560.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Collapse(bool),
    Pick(&'static str),
}

struct App {
    collapsed: bool,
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
            collapsed: false,
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn view(collapsed: bool) -> Element<'static, Message> {
        use shadcn_iced::prelude::lucide;

        let nav = sidebar()
            .group(
                group("Platform")
                    .item(
                        item("Playground")
                            .icon(lucide::SQUARE_TERMINAL)
                            .on_press(Message::Pick("Playground")),
                    )
                    .item(
                        // With nested items, hidden while collapsed.
                        item("Models")
                            .icon(lucide::BOT)
                            .on_press(Message::Pick("Models"))
                            .child(item("Explorer").on_press(Message::Pick("Explorer"))),
                    ),
            )
            .collapsed(collapsed)
            .on_toggle(Message::Collapse);

        layout(nav, text("Main"))
    }

    fn interface(&mut self) -> UserInterface<'static, Message, iced::Theme, Renderer> {
        UserInterface::build(
            Self::view(self.collapsed),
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

        for message in messages {
            if let Message::Collapse(collapsed) = message {
                self.collapsed = collapsed;
            }
        }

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
fn a_button_keeps_the_focus_when_the_sidebar_collapses_and_expands() {
    let mut app = App::new();
    let ctrl_b = || (Key::Character("b".into()), keyboard::Modifiers::CTRL);

    app.tab();
    app.tab();
    let focused = app.focused();
    assert_eq!(focused.len(), 1, "Models is focused: {focused:?}");
    let models = focused[0];

    let (key, modifiers) = ctrl_b();
    app.press(key, modifiers);
    assert!(app.collapsed);
    let focused = app.focused();
    assert_eq!(focused.len(), 1, "still focused once collapsed");
    assert!(focused[0].width < models.width, "{focused:?}");

    let (key, modifiers) = ctrl_b();
    app.press(key, modifiers);
    assert!(!app.collapsed);
    assert_eq!(app.focused(), vec![models], "still focused once expanded");
}
