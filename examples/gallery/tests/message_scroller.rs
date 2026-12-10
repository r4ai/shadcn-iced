//! `shadcn_iced::message_scroller::scroll_to_end` brings the newest message
//! into view, from a scroller anchored at the bottom.
use iced::futures::StreamExt;
use iced::widget::{Id, text};
use iced::{Element, Event, Point, Rectangle, Size, Vector, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::core::widget::operation::{self, Operation, Scrollable};
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use iced_test::runtime::{Action, task};
use shadcn_iced::message_scroller::{self, message_scroller};

const SIZE: Size = Size::new(400.0, 300.0);
const ID: &str = "chat";

#[derive(Debug, Clone)]
enum Message {}

struct App {
    renderer: Renderer,
    cache: Option<Cache>,
    cursor: mouse::Cursor,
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
            renderer,
            cache: Some(Cache::default()),
            cursor: mouse::Cursor::Unavailable,
        }
    }

    fn view() -> Element<'static, Message> {
        message_scroller((0..40).map(|line| text(format!("Message {line}")).into()))
            .id(ID)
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
        let mut messages = Vec::new();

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
    }

    fn operate(&mut self, mut operation: Box<dyn Operation>) {
        let mut interface = self.interface();

        loop {
            interface.operate(&self.renderer, operation.as_mut());

            match operation.finish() {
                operation::Outcome::Chain(next) => operation = next,
                _ => break,
            }
        }

        self.cache = Some(interface.into_cache());
    }

    /// Runs the widget operations of a task, like the runtime.
    fn run(&mut self, task: iced::Task<Message>) {
        let Some(stream) = task::into_stream(task) else {
            return;
        };

        for action in iced::futures::executor::block_on(stream.collect::<Vec<_>>()) {
            if let Action::Widget(operation) = action {
                self.operate(operation);
            }
        }
    }

    /// How far down the content of the scroller is scrolled, and how far it
    /// can be.
    fn scrolled(&mut self) -> (f32, f32) {
        struct Find(Option<(f32, f32)>);

        impl Operation for Find {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }

            fn scrollable(
                &mut self,
                id: Option<&Id>,
                bounds: Rectangle,
                content_bounds: Rectangle,
                translation: Vector,
                _state: &mut dyn Scrollable,
            ) {
                if id == Some(&Id::new(ID)) {
                    self.0 = Some((
                        translation.y,
                        (content_bounds.height - bounds.height).max(0.0),
                    ));
                }
            }
        }

        let mut find = Find(None);
        let mut interface = self.interface();
        interface.operate(&self.renderer, &mut find);
        self.cache = Some(interface.into_cache());

        find.0.expect("the scroller")
    }

    fn wheel_up(&mut self) {
        let position = Point::new(200.0, 150.0);
        self.cursor = mouse::Cursor::Available(position);
        self.dispatch(Event::Mouse(mouse::Event::CursorMoved { position }));
        self.dispatch(Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y: 400.0 },
        }));
    }
}

#[test]
fn scroll_to_end_shows_the_newest_message() {
    let mut app = App::new();

    let (scrolled, max) = app.scrolled();
    assert!(max > 400.0, "the messages overflow: {max}");
    assert!(
        (scrolled - max).abs() < 1.0,
        "anchored to the newest message: {scrolled} of {max}"
    );

    app.wheel_up();
    let (scrolled, _) = app.scrolled();
    assert!(scrolled < max, "scrolled up: {scrolled}");

    app.run(message_scroller::scroll_to_end(ID));

    let (scrolled, max) = app.scrolled();
    assert!(
        (scrolled - max).abs() < 1.0,
        "back to the newest message: {scrolled} of {max}"
    );
}
