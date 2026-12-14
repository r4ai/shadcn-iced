//! A `shadcn_iced::scroll_area` clicked, then left with Tab: the arrow keys
//! are no longer its own. Overflowing, it is a stop of the Tab order
//! (`tabIndex` of Base UI viewports).
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{column, text};
use iced::{Element, Event, Point, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Operation};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::radio_group::radio_group;
use shadcn_iced::scroll_area::scroll_area;

const SIZE: Size = Size::new(400.0, 400.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Pick(usize),
}

struct App {
    lines: usize,
    messages: Vec<Message>,
    cursor: mouse::Cursor,
    renderer: Renderer,
    cache: Option<Cache>,
}

impl App {
    fn new() -> Self {
        Self::with_lines(40)
    }

    fn with_lines(lines: usize) -> Self {
        shadcn_iced::animation::set_enabled(false);

        let renderer = iced::futures::executor::block_on(Renderer::new(
            shadcn_iced::font::sans(),
            iced::Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("a headless renderer");

        Self {
            lines,
            messages: Vec::new(),
            cursor: mouse::Cursor::Unavailable,
            renderer,
            cache: Some(Cache::default()),
        }
    }

    /// A scroll area of text, then a radio group.
    fn view(lines: usize) -> Element<'static, Message> {
        let lines = column((0..lines).map(|line| text(format!("Line {line}")).into()));

        column![
            scroll_area(lines).height(120),
            radio_group(Some(0), Message::Pick)
                .option(0, "Default")
                .option(1, "Comfortable")
                .option(2, "Compact"),
        ]
        .spacing(16)
        .into()
    }

    fn interface(&mut self) -> UserInterface<'static, Message, iced::Theme, Renderer> {
        UserInterface::build(
            Self::view(self.lines),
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
                self.cursor,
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
        self.tap(Named::Tab);
        self.operate(operation::focusable::focus_next::<()>());
    }

    fn click(&mut self, position: Point) {
        self.cursor = mouse::Cursor::Available(position);
        self.dispatch(Event::Mouse(mouse::Event::CursorMoved { position }));
        self.dispatch(Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        )));
        self.dispatch(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        )));
    }
}

#[test]
fn the_arrows_reach_a_group_tabbed_to_after_a_scroll_area_was_clicked() {
    let mut app = App::new();

    app.click(Point::new(40.0, 40.0));
    app.tab();
    app.tap(Named::ArrowDown);

    assert_eq!(app.messages, [Message::Pick(1)]);
}

#[test]
fn an_overflowing_scroll_area_is_a_tab_stop() {
    let mut app = App::new();

    app.tab();
    // The arrows scroll the area, which has the focus.
    app.tap(Named::ArrowDown);
    assert!(app.messages.is_empty());

    app.tab();
    app.tap(Named::ArrowDown);
    assert_eq!(app.messages, [Message::Pick(1)]);
}

#[test]
fn a_scroll_area_that_does_not_overflow_is_not_a_tab_stop() {
    let mut app = App::with_lines(2);

    app.tab();
    app.tap(Named::ArrowDown);
    assert_eq!(app.messages, [Message::Pick(1)]);
}
