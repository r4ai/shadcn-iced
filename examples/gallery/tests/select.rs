//! The highlight of the list of `shadcn_iced::select`: when it opens again,
//! and on a disabled option.
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Point, Rectangle, Size, Theme, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Operation, Outcome};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use iced_test::selector::{Candidate, Selector};
use shadcn_iced::select::select;

const SIZE: Size = Size::new(400.0, 500.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Select(&'static str),
}

/// A select whose value lives in the application.
struct App {
    selected: &'static str,
    picked: Vec<&'static str>,
    renderer: Renderer,
    cache: Option<Cache>,
    cursor: mouse::Cursor,
}

impl App {
    fn new(selected: &'static str) -> Self {
        shadcn_iced::animation::set_enabled(false);

        let renderer = iced::futures::executor::block_on(Renderer::new(
            shadcn_iced::font::sans(),
            iced::Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("a headless renderer");

        Self {
            selected,
            picked: Vec::new(),
            renderer,
            cache: Some(Cache::default()),
            cursor: mouse::Cursor::Unavailable,
        }
    }

    fn view(selected: &'static str) -> Element<'static, Message> {
        iced::widget::container(
            select(Some(selected), Message::Select)
                .option("Apple", "Apple")
                .option("Banana", "Banana")
                .option("Cherry", "Cherry")
                .disabled_option("Durian", "Durian"),
        )
        .padding(40)
        .into()
    }

    fn interface(&mut self) -> UserInterface<'static, Message, Theme, Renderer> {
        UserInterface::build(
            Self::view(self.selected),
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
                self.cursor,
                &mut self.renderer,
                &mut clipboard::Null,
                &mut messages,
            );
        }

        self.cache = Some(interface.into_cache());

        for Message::Select(value) in messages {
            self.picked.push(value);
            self.selected = value;
        }
    }

    fn move_to(&mut self, position: Point) {
        self.cursor = mouse::Cursor::Available(position);
        self.dispatch(Event::Mouse(mouse::Event::CursorMoved { position }));
    }

    fn click(&mut self, position: Point) {
        self.move_to(position);
        self.dispatch(Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        )));
        self.dispatch(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        )));
    }

    fn press(&mut self, key: Named) {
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

    /// The visible bounds of the last text `label`, if any.
    fn visible(&mut self, label: &str) -> Option<Rectangle> {
        let label = label.to_owned();
        let mut interface = self.interface();

        let mut operation = (move |candidate: Candidate<'_>| match &candidate {
            Candidate::Text { content, .. } if *content == label => candidate.visible_bounds(),
            _ => None,
        })
        .find_all();

        interface.operate(&self.renderer, &mut operation::black_box(&mut operation));
        self.cache = Some(interface.into_cache());

        match operation.finish() {
            Outcome::Some(bounds) => bounds.into_iter().rfind(|bounds| bounds.height > 0.0),
            _ => None,
        }
    }

    fn center(&mut self, label: &str) -> Point {
        self.visible(label)
            .unwrap_or_else(|| panic!("{label:?} is visible"))
            .center()
    }
}

#[test]
fn a_list_dismissed_after_a_hover_highlights_the_selection_again() {
    let mut app = App::new("Apple");

    // Open the list, hover another option, and dismiss it.
    let trigger = app.center("Apple");
    app.click(trigger);
    let banana = app.center("Banana");
    app.move_to(banana);
    app.press(Named::Escape);
    assert!(app.picked.is_empty());

    // Opened again with the keyboard, away from the pointer: the selected
    // option is highlighted.
    app.move_to(Point::new(390.0, 490.0));
    app.press(Named::Enter);
    app.press(Named::Enter);

    assert_eq!(app.picked, ["Apple"]);
}

#[test]
fn a_list_opened_after_a_change_highlights_the_new_selection() {
    let mut app = App::new("Apple");

    let trigger = app.center("Apple");
    app.click(trigger);
    let banana = app.center("Banana");
    app.move_to(banana);
    app.press(Named::Escape);

    // The application selects another option meanwhile.
    app.selected = "Cherry";
    app.move_to(Point::new(390.0, 490.0));
    app.press(Named::Enter);
    app.press(Named::Enter);

    assert_eq!(app.picked, ["Cherry"]);
}

#[test]
fn the_keys_highlight_a_disabled_option_without_selecting_it() {
    let mut app = App::new("Apple");

    let trigger = app.center("Apple");
    app.click(trigger);
    app.move_to(Point::new(390.0, 490.0));

    // Like Base UI, `End` stops on the disabled option, where `Enter` does
    // nothing: the list stays open.
    app.press(Named::End);
    app.press(Named::Enter);
    assert!(app.picked.is_empty());
    assert!(app.visible("Banana").is_some());

    app.press(Named::ArrowUp);
    app.press(Named::Enter);
    assert_eq!(app.picked, ["Cherry"]);
}
