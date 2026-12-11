//! The focus of the controls of a region handling keys (`keys`, like the
//! `onKeyDownCapture` of a carousel).

use iced::advanced::widget::{Id, Operation};
use iced::keyboard::{self, key::Named};
use iced::{Event, Font, Pixels, Point, Rectangle, Size, mouse};
use iced_test::core::renderer::Headless;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use shadcn_iced::button::button;
use shadcn_iced::primitive::{Focus, keys};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Message {
    Press,
    Next,
}

#[derive(Default)]
struct Focused(Vec<bool>);

impl Operation for Focused {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(focus) = state.downcast_mut::<Focus>()
            && focus.is_focused()
        {
            self.0.push(focus.is_visible());
        }
    }
}

fn key(named: Named) -> Event {
    let key = keyboard::Key::Named(named);

    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::default(),
        repeat: false,
        text: None,
    })
}

/// A key the region handles still makes the focus of the control clicked
/// visible, like `:focus-visible` in a browser.
#[test]
fn a_key_handled_by_the_region_shows_the_focus_of_the_control_clicked() {
    let mut renderer = iced_test::futures::futures::executor::block_on(iced::Renderer::new(
        Font::with_name("Fira Sans"),
        Pixels(16.0),
        None,
    ))
    .expect("a headless renderer");

    let view = || -> iced::Element<'static, Message> {
        keys(
            button("Next").on_press(Message::Press),
            |key, _| match key {
                keyboard::Key::Named(Named::ArrowRight) => Some(Message::Next),
                _ => None,
            },
        )
        .into()
    };

    let mut cache = Cache::default();
    let mut messages = Vec::new();
    let cursor = mouse::Cursor::Available(Point::new(10.0, 10.0));
    let size = Size::new(200.0, 100.0);

    let mut focused = |events: &[Event], messages: &mut Vec<Message>| {
        let mut ui = UserInterface::build(view(), size, std::mem::take(&mut cache), &mut renderer);
        let _ = ui.update(
            events,
            cursor,
            &mut renderer,
            &mut iced::advanced::clipboard::Null,
            messages,
        );
        let mut operation = Focused::default();
        ui.operate(&renderer, &mut operation);
        cache = ui.into_cache();
        operation.0
    };

    let clicked = focused(
        &[
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ],
        &mut messages,
    );
    assert_eq!(clicked, [false], "focused with the pointer, no ring");

    let after_key = focused(&[key(Named::ArrowRight)], &mut messages);
    assert_eq!(after_key, [true], "the ring shows once a key is pressed");
    assert_eq!(messages, [Message::Press, Message::Next]);
}
