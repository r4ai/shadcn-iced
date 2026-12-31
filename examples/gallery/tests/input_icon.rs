//! The leading icon of an input: next to the text, and part of the field for
//! the pointer.
use iced::advanced::Widget as _;
use iced::advanced::shell::{Bus, Waker};
use iced::widget::container;
use iced::{Element, Event, Point, Rectangle, Size, mouse, window};
use iced_test::runtime::{UserInterface, user_interface};
use iced_test::simulator::{self, Simulator};
use shadcn_iced::icon::lucide;
use shadcn_iced::input::{Input, input};

const SIZE: Size = Size::new(400.0, 200.0);

/// Where the input starts.
const ORIGIN: f32 = 20.0;

fn field<'a>() -> Input<'a, String> {
    input("Start time", "").icon(lucide::CLOCK_2).width(200)
}

fn simulator<'a>(input: impl Into<Element<'a, String>>) -> Simulator<'a, String> {
    shadcn_iced::animation::set_enabled(false);

    Simulator::with_size(
        iced::Settings::default(),
        SIZE,
        container(input.into()).padding(ORIGIN)._boxed(),
    )
}

/// The bounds of the icon, relative to the input.
fn icon_bounds(ui: &mut Simulator<'_, String>) -> Rectangle {
    let icon = lucide::CLOCK_2.codepoint().to_string();
    let bounds = ui.find(icon.as_str()).expect("the icon").bounds();

    bounds - iced::Vector::new(ORIGIN, ORIGIN)
}

#[test]
fn the_icon_is_drawn_before_the_text() {
    for input in [field(), field().text_size(12), field().chromeless(true)] {
        let bounds = icon_bounds(&mut simulator(input));

        // `px-2.5` and the border, then centered in the `h-8` field.
        assert_eq!(bounds.x, 11.0);
        assert_eq!(bounds.center_y(), 16.0);
        assert_eq!(bounds.height, 16.0);
    }
}

#[test]
fn the_icon_follows_the_padding() {
    let bounds = icon_bounds(&mut simulator(field().padding([10, 30])));

    assert_eq!(bounds.x, 30.0);
    assert_eq!(bounds.center_y(), 20.0);
}

#[test]
fn the_icon_keeps_the_width_of_the_input() {
    let width = |input: Input<'static, String>| {
        let field = container(Element::from(input)).id("field");
        let mut ui = simulator(container(field).width(360)._boxed());

        ui.find(iced_test::selector::id("field"))
            .expect("the input")
            .bounds()
            .width
    };
    let icon = || input("Start time", "").icon(lucide::CLOCK_2);

    // Inputs fill the available width by default.
    assert_eq!(width(input("Start time", "")), 360.0);
    assert_eq!(width(icon()), 360.0);
    assert_eq!(width(icon().width(150)), 150.0);
}

#[test]
fn a_press_on_the_icon_focuses_the_input() {
    let mut ui = simulator(field().on_input(|value| value));
    let icon = icon_bounds(&mut ui).center();

    ui.point_at(Point::new(ORIGIN + icon.x, ORIGIN + icon.y));
    let _ = ui.simulate(simulator::click());
    let _ = ui.typewrite("9");

    assert_eq!(ui.into_messages().collect::<Vec<_>>(), ["9"]);
}

#[test]
fn an_input_stays_focused_when_its_icon_comes_and_goes() {
    shadcn_iced::animation::set_enabled(false);

    let field = |icon: bool| -> Element<'static, String> {
        let input = input("Start time", "").on_input(|value| value);

        if icon {
            input.icon(lucide::CLOCK_2).into()
        } else {
            input.into()
        }
    };

    for icon in [false, true] {
        let mut renderer = iced::Renderer::new(iced::advanced::renderer::Settings::default());
        let mut cache = user_interface::Cache::default();
        let mut messages = Vec::new();

        // Focus the input, then type in the view built next.
        let press: Vec<Event> = simulator::click().collect();
        let key: Vec<Event> = simulator::typewrite("9").collect();

        for (icon, events) in [(icon, press), (!icon, key)] {
            let mut ui = UserInterface::build(field(icon), SIZE, cache, &mut renderer);
            let mut bus = Bus::new();

            let _ = ui.update(
                &window::Headless,
                &Waker::noop(),
                &events,
                mouse::Cursor::Available(Point::new(100.0, 16.0)),
                &mut renderer,
                &mut bus,
            );
            messages.extend(bus);
            cache = ui.into_cache();
        }

        assert_eq!(messages, ["9"], "with the icon first: {icon}");
    }
}
