//! The content of a `shadcn_iced::primitive::layer` closed, then opened
//! again: it starts over, like the content of Radix, which is unmounted.
use iced::widget::{column, scrollable, text};
use iced::{Element, Event, Point, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::primitive::layer;

const SIZE: Size = Size::new(400.0, 400.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Scrolled(f32),
}

struct App {
    open: bool,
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
            open: true,
            messages: Vec::new(),
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn view(open: bool) -> Element<'static, Message> {
        let lines = column((0..50).map(|line| text(format!("Line {line}")).into()));
        let content = scrollable(lines)
            .height(100)
            .width(200)
            .on_scroll(|viewport| Message::Scrolled(viewport.absolute_offset().y));

        layer::layer(text("Page"), content, open).into()
    }

    fn dispatch(&mut self, event: Event) {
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
            let _ = interface.update(
                &[event],
                mouse::Cursor::Available(Point::new(200.0, 200.0)),
                &mut self.renderer,
                &mut clipboard::Null,
                &mut self.messages,
            );
        }

        self.cache = Some(interface.into_cache());
    }

    fn redraw(&mut self) {
        self.dispatch(Event::Window(window::Event::RedrawRequested(
            iced::time::Instant::now(),
        )));
    }

    fn scroll(&mut self, lines: f32) {
        self.dispatch(Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -lines },
        }));
    }
}

#[test]
fn a_layer_opened_again_starts_its_content_over() {
    let mut app = App::new();

    app.redraw();
    app.scroll(20.0);
    assert!(
        matches!(app.messages.last(), Some(Message::Scrolled(y)) if *y > 0.0),
        "scrolled down: {:?}",
        app.messages
    );

    app.open = false;
    app.redraw();
    app.open = true;
    app.redraw();
    app.messages.clear();
    app.scroll(-1.0);

    assert!(
        app.messages.iter().all(|Message::Scrolled(y)| *y == 0.0),
        "the offset was kept: {:?}",
        app.messages
    );
}
