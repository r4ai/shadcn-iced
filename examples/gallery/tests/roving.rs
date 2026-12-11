//! The tab order of a roving group (`shadcn_iced::primitive::roving`): one
//! stop, which follows the focus once it is inside.
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{column, row, text};
use iced::{Element, Event, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::primitive::{Pressable, roving};

const SIZE: Size = Size::new(400.0, 300.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Before,
    Item(usize),
    After,
}

struct App {
    messages: Vec<Message>,
    renderer: Renderer,
    cache: Option<Cache>,
}

fn control(label: &str, message: Message, tab_stop: bool) -> Pressable<'static, Message> {
    Pressable::new(text(label.to_owned()))
        .on_press(message)
        .focusable(true)
        .tab_stop(tab_stop)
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

    /// A button, a group of four controls whose first one is the stop (like
    /// the triggers of a menubar) followed by two disabled ones, the first
    /// focusable when disabled (like a Base UI tab), and another button.
    fn view() -> Element<'static, Message> {
        let items = (0..6).map(|index| {
            control(&format!("Item {index}"), Message::Item(index), index == 0)
                .disabled(index >= 4)
                .focusable_when_disabled(index == 4)
                .into()
        });

        column![
            control("Before", Message::Before, true),
            roving(row(items).spacing(8)).single_tab_stop(true),
            control("After", Message::After, true),
        ]
        .spacing(8)
        .into()
    }

    fn interface(&mut self) -> UserInterface<'static, Message, iced::Theme, Renderer> {
        UserInterface::build(
            Self::view(),
            SIZE,
            self.cache.take().unwrap(),
            &mut self.renderer,
        )
    }

    fn dispatch(&mut self, event: Event) {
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
                &mut self.messages,
            );
        }

        self.cache = Some(interface.into_cache());
    }

    fn tap(&mut self, key: Named) {
        let key = Key::Named(key);
        let physical =
            keyboard::key::Physical::Unidentified(keyboard::key::NativeCode::Unidentified);

        self.dispatch(Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: physical,
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
            text: None,
            repeat: false,
        }));
        self.dispatch(Event::Keyboard(keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key,
            physical_key: physical,
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
        }));
    }

    /// Runs a focus operation like the runtime does on (Shift+)Tab.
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
        self.operate(operation::focusable::focus_next::<()>());
    }

    fn shift_tab(&mut self) {
        self.operate(operation::focusable::focus_previous::<()>());
    }

    /// What Enter presses: the focused control.
    fn focused(&mut self) -> Option<Message> {
        self.messages.clear();
        self.tap(Named::Enter);
        self.messages.pop()
    }
}

#[test]
fn tab_reaches_the_stop_of_a_group_then_leaves_it() {
    let mut app = App::new();

    app.tab();
    assert_eq!(app.focused(), Some(Message::Before));
    app.tab();
    assert_eq!(app.focused(), Some(Message::Item(0)));
    app.tab();
    assert_eq!(app.focused(), Some(Message::After));
    app.shift_tab();
    assert_eq!(app.focused(), Some(Message::Item(0)));
}

#[test]
fn shift_tab_leaves_a_group_from_any_of_its_controls() {
    let mut app = App::new();

    app.tab();
    app.tab();
    app.tap(Named::ArrowRight);
    app.tap(Named::ArrowRight);
    app.tap(Named::ArrowRight);
    assert_eq!(app.focused(), Some(Message::Item(3)));

    app.shift_tab();
    assert_eq!(app.focused(), Some(Message::Before));
}

#[test]
fn tab_leaves_a_group_from_any_of_its_controls() {
    let mut app = App::new();

    app.tab();
    app.tab();
    app.tap(Named::ArrowRight);
    assert_eq!(app.focused(), Some(Message::Item(1)));

    app.tab();
    assert_eq!(app.focused(), Some(Message::After));
}

#[test]
fn the_arrows_reach_a_control_focusable_when_disabled() {
    let mut app = App::new();

    app.tab();
    app.tab();
    // Backwards from the first item, past the disabled item 5, onto the
    // item 4, which Enter does not press.
    app.tap(Named::ArrowLeft);
    assert_eq!(app.focused(), None);
    app.tap(Named::ArrowLeft);
    assert_eq!(app.focused(), Some(Message::Item(3)));

    // Forwards from the item 4, past the item 5, around to the first.
    app.tap(Named::ArrowRight);
    app.tap(Named::ArrowRight);
    assert_eq!(app.focused(), Some(Message::Item(0)));
}
