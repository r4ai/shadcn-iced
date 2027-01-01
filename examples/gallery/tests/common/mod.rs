//! A headless application: unlike `Simulator`, it gives the messages to a
//! state, rebuilds the view after every event and runs widget operations.
#![allow(dead_code)] // Each test uses a part of it.

use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::time::Instant;
use iced::{Element, Event, Point, Rectangle, Size, Theme, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::{Headless, Style};
use iced_test::core::widget::operation::{Operation, Outcome, black_box, focusable};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use iced_test::selector::{self, Selector};
use iced_test::simulator;

const SIZE: Size = Size::new(800.0, 600.0);

pub struct Ui<S, Message: 'static> {
    pub state: S,
    /// The messages produced so far.
    pub messages: Vec<Message>,
    view: fn(&S) -> Element<'_, Message>,
    apply: fn(&mut S, &Message),
    cursor: mouse::Cursor,
    renderer: Renderer,
    cache: Cache,
}

impl<S, Message> Ui<S, Message> {
    pub fn new(state: S, view: fn(&S) -> Element<'_, Message>) -> Self {
        shadcn_iced::animation::set_enabled(false);

        let renderer = iced::futures::executor::block_on(Renderer::new(
            shadcn_iced::font::sans(),
            iced::Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("a headless renderer");

        Self {
            state,
            messages: Vec::new(),
            view,
            apply: |_, _| {},
            cursor: mouse::Cursor::Unavailable,
            renderer,
            cache: Cache::default(),
        }
    }

    /// Gives the messages to `apply`, to change the state.
    pub fn on_message(mut self, apply: fn(&mut S, &Message)) -> Self {
        self.apply = apply;
        self
    }

    /// Runs `f` with the interface built from the current state.
    fn with(
        &mut self,
        f: impl FnOnce(&mut UserInterface<'_, Message, Theme, Renderer>, &mut Renderer),
    ) {
        let mut ui = UserInterface::build(
            (self.view)(&self.state),
            SIZE,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );

        f(&mut ui, &mut self.renderer);
        self.cache = ui.into_cache();
    }

    /// Handles `event`, without the frame that follows it.
    pub fn update(&mut self, event: Event) {
        let cursor = self.cursor;
        let mut messages = Vec::new();

        self.with(|ui, renderer| {
            let clipboard = &mut clipboard::Null;
            let _ = ui.update(&[event], cursor, renderer, clipboard, &mut messages);
        });

        for message in &messages {
            (self.apply)(&mut self.state, message);
        }

        self.messages.extend(messages);
    }

    pub fn redraw(&mut self) {
        self.update(Event::Window(
            window::Event::RedrawRequested(Instant::now()),
        ));
    }

    /// Handles `events`, each followed by a frame.
    pub fn send(&mut self, events: impl IntoIterator<Item = Event>) {
        for event in events {
            self.update(event);
            self.redraw();
        }
    }

    /// Presses and releases `key`.
    pub fn tap(&mut self, key: impl Into<Key>) {
        self.press(key, Modifiers::default());
    }

    pub fn press(&mut self, key: impl Into<Key>, modifiers: Modifiers) {
        let key = key.into();
        self.send([
            press_key(key.clone(), modifiers),
            simulator::release_key(key),
        ]);
    }

    /// Presses <kbd>Tab</kbd> and moves the focus, like an application.
    pub fn tab(&mut self) {
        self.tap(Named::Tab);
        self.operate(Box::new(focusable::focus_next::<()>()));
    }

    pub fn shift_tab(&mut self) {
        self.press(Named::Tab, Modifiers::SHIFT);
        self.operate(Box::new(focusable::focus_previous::<()>()));
    }

    /// Moves the mouse.
    pub fn move_to(&mut self, position: Point) {
        self.cursor = mouse::Cursor::Available(position);
        self.send([Event::Mouse(mouse::Event::CursorMoved { position })]);
    }

    /// Clicks the text `label`.
    pub fn click(&mut self, label: &'static str) {
        let position = self.center(label).expect(label);
        self.move_to(position);
        self.send(simulator::click());
    }

    /// Turns the wheel, up if `pixels` is positive.
    pub fn wheel(&mut self, pixels: f32) {
        self.send([Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y: pixels },
        })]);
    }

    pub fn operate(&mut self, mut operation: Box<dyn Operation>) {
        self.with(|ui, renderer| {
            loop {
                ui.operate(renderer, operation.as_mut());

                match operation.finish() {
                    Outcome::Chain(next) => operation = next,
                    _ => break,
                }
            }
        });
    }

    pub fn find_all<T: Clone + Send>(
        &mut self,
        selector: impl Selector<Output = T> + Send,
    ) -> Vec<T> {
        let mut operation = selector.find_all();
        self.with(|ui, renderer| ui.operate(renderer, &mut black_box(&mut operation)));

        match operation.finish() {
            Outcome::Some(found) => found,
            _ => Vec::new(),
        }
    }

    /// The center of the last text `label` that is visible, if any.
    pub fn center(&mut self, label: &'static str) -> Option<Point> {
        self.find_all(label)
            .iter()
            .filter_map(selector::Text::visible_bounds)
            .rfind(|bounds| bounds.height > 0.0)
            .map(|bounds| bounds.center())
    }

    /// The bounds of the focused widget, which is the only one.
    #[track_caller]
    pub fn focused(&mut self) -> Rectangle {
        let focused = self.find_all(selector::is_focused());
        assert_eq!(focused.len(), 1, "one widget is focused: {focused:?}");
        focused[0].bounds()
    }

    pub fn draw(&mut self) {
        let cursor = self.cursor;
        self.with(|ui, renderer| ui.draw(renderer, &Theme::Light, &Style::default(), cursor));
    }
}

/// `simulator::press_key`, with modifiers.
pub fn press_key(key: impl Into<Key>, with: Modifiers) -> Event {
    let mut event = simulator::press_key(key, None);

    if let Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. }) = &mut event {
        *modifiers = with;
    }

    event
}
