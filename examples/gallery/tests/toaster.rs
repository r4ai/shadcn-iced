//! The toasts of `shadcn_iced::sonner` removed while pressed.
use iced::time::{Duration, Instant};
use iced::widget::{container, text};
use iced::{Element, Event, Point, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::Headless;
use iced_test::renderer::Renderer;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use iced_test::simulator::Simulator;
use shadcn_iced::sonner;

const SIZE: Size = Size::new(800.0, 600.0);

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Dismiss(u64),
}

fn view(toasts: &[u64]) -> Element<'static, Message> {
    let toasts: Vec<_> = toasts
        .iter()
        .map(|&id| sonner::Toast::new(id, "Saved"))
        .collect();

    sonner::toaster(
        container(text("Outside")).padding(20),
        &toasts,
        Message::Dismiss,
    )
    .into()
}

struct App {
    toasts: Vec<u64>,
    cursor: mouse::Cursor,
    messages: Vec<Message>,
    renderer: Renderer,
    cache: Option<Cache>,
}

impl App {
    fn new(toasts: Vec<u64>) -> Self {
        shadcn_iced::animation::set_enabled(false);

        let renderer = iced::futures::executor::block_on(Renderer::new(
            shadcn_iced::font::sans(),
            iced::Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("a headless renderer");

        Self {
            toasts,
            cursor: mouse::Cursor::Unavailable,
            messages: Vec::new(),
            renderer,
            cache: Some(Cache::default()),
        }
    }

    fn dispatch(&mut self, event: Event) {
        let mut interface = UserInterface::build(
            view(&self.toasts),
            SIZE,
            self.cache.take().unwrap(),
            &mut self.renderer,
        );

        let _ = interface.update(
            &[event],
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );

        self.cache = Some(interface.into_cache());
    }

    fn redraw(&mut self, at: Instant) {
        self.dispatch(Event::Window(window::Event::RedrawRequested(at)));
    }

    fn move_to(&mut self, position: Point) {
        self.cursor = mouse::Cursor::Available(position);
        self.dispatch(Event::Mouse(mouse::Event::CursorMoved { position }));
    }
}

/// The center of the toast titled "Saved".
fn saved() -> Point {
    let mut ui = Simulator::with_size(iced::Settings::default(), SIZE, view(&[1]));
    let _ = ui.simulate([Event::Window(
        window::Event::RedrawRequested(Instant::now()),
    )]);

    ui.find("Saved")
        .expect("the toast")
        .visible_bounds()
        .expect("a visible toast")
        .center()
}

#[test]
fn toasts_removed_while_pressed_leave_the_timers_of_the_next_ones_running() {
    let toast = saved();
    let mut app = App::new(vec![1]);
    let start = Instant::now();

    app.redraw(start);
    app.move_to(toast);
    app.dispatch(Event::Mouse(mouse::Event::ButtonPressed(
        mouse::Button::Left,
    )));

    // Cleared by the application while the button is held.
    app.toasts.clear();
    app.redraw(start);
    app.dispatch(Event::Mouse(mouse::Event::ButtonReleased(
        mouse::Button::Left,
    )));
    app.move_to(Point::new(30.0, 30.0));

    app.toasts.push(2);
    app.redraw(start);
    app.redraw(start + Duration::from_secs(1));
    app.redraw(start + Duration::from_secs(6));

    assert!(app.messages.contains(&Message::Dismiss(2)));
}

#[test]
fn a_toast_past_the_limit_still_times_out() {
    shadcn_iced::animation::set_enabled(false);

    let toasts = [
        shadcn_iced::toast::Toast::new(1, "First"),
        shadcn_iced::toast::Toast::new(2, "Second"),
    ];
    let view = shadcn_iced::toast::toaster(
        container(text("Outside")).padding(20),
        &toasts,
        Message::Dismiss,
    )
    .limit(1);

    let mut ui = Simulator::with_size(iced::Settings::default(), SIZE, view);
    let start = Instant::now();
    let redraw = |at| Event::Window(window::Event::RedrawRequested(at));
    let _ = ui.simulate([
        redraw(start),
        redraw(start + Duration::from_secs(1)),
        redraw(start + Duration::from_secs(10)),
    ]);
    let messages: Vec<_> = ui.into_messages().collect();

    assert!(messages.contains(&Message::Dismiss(1)), "{messages:?}");
}
