//! Renders gallery pages headlessly to PNG files, for visual QA.
//!
//! ```sh
//! cargo run -p gallery --bin snapshot -- [page-id[:mode]...] [ACTIONS] [--live ACTIONS]
//! ```
//!
//! Actions:
//! - `--click "Label"`: clicks the text widget with that content,
//! - `--at X,Y`: clicks at a logical position,
//! - `--hover X,Y`: moves the cursor to a logical position,
//! - `--scroll DY`: scrolls down by `DY` pixels under the cursor,
//! - `--type "text"`: types some text,
//! - `--key escape|enter|tab|down|up`: taps a key,
//! - `--wait MS`: lets time pass (for hover delays and timers).
//!
//! Theme options: `--base NAME`, `--accent NAME`, `--chart NAME`,
//! `--radius none|small|medium|large`, `--menu-color
//! inverted|translucent|inverted-translucent`, `--menu-accent bold`,
//! `--heading geist|inter`, and `--customize` to open the customizer.
//!
//! Animations are disabled unless `--animations` is passed, e.g. to capture
//! a frame in the middle of one with `--animations --live --click Open --wait 75`.
//!
//! Actions before `--live` produce messages that update the gallery (the view
//! is rebuilt after each one). Actions after `--live` are performed on the
//! final interface right before the snapshot, so internal widget state (focus,
//! hover, self-managed overlays) is captured.
//!
//! Snapshots are written to `target/snapshots/`.
use gallery::{APPS, CHARTS, Gallery, Message, PAGES, Page};
use shadcn_iced::Mode;

use iced::advanced::Widget as _;
use iced::keyboard::{Key, key::Named};
use iced::{Point, mouse};
use iced_test::simulator::{self, Simulator};
use std::path::PathBuf;

#[derive(Debug, Clone)]
enum Action {
    Click(String),
    At(Point),
    Hover(Point),
    Scroll(f32),
    Type(String),
    Key(Key),
    Wait(u64),
}

/// What a page id renders on its own instead of the gallery.
#[derive(Clone, Copy)]
enum Alone {
    /// An example app, as on the website.
    App(&'static Page),
    /// Every chart of a chart page, one after the other.
    Charts(&'static Page),
}

/// The gallery on its page, or a page rendered on its own.
fn view<'a>(gallery: &'a Gallery, alone: Option<Alone>) -> iced::Element<'a, Message> {
    match alone {
        Some(Alone::App(page)) => gallery::view_example(gallery, page, 0),
        Some(Alone::Charts(page)) => iced::widget::container((page.view)(gallery))
            .padding(16)
            .style(|theme: &iced::Theme| iced::widget::container::Style {
                background: Some(shadcn_iced::tokens(theme).palette.background.into()),
                ..Default::default()
            })
            .width(iced::Fill)
            .height(iced::Fill)
            ._boxed(),
        None => gallery.view(),
    }
}

fn point(value: &str) -> Point {
    let (x, y) = value.split_once(',').expect("X,Y");
    Point::new(x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

fn key(value: &str) -> Key {
    match value {
        "escape" => Key::Named(Named::Escape),
        "enter" => Key::Named(Named::Enter),
        "tab" => Key::Named(Named::Tab),
        "down" => Key::Named(Named::ArrowDown),
        "up" => Key::Named(Named::ArrowUp),
        "space" => Key::Named(Named::Space),
        other => Key::Character(other.into()),
    }
}

fn perform(ui: &mut Simulator<'_, Message>, action: &Action) {
    match action {
        Action::Click(label) => {
            if let Err(error) = ui.click(label.as_str()) {
                eprintln!("click {label:?}: {error}");
            }
        }
        Action::At(position) => {
            ui.point_at(*position);
            let _ = ui.simulate(simulator::click());
        }
        Action::Hover(position) => {
            ui.point_at(*position);
            let _ = ui.simulate([iced::Event::Mouse(mouse::Event::CursorMoved {
                position: *position,
            })]);
        }
        Action::Scroll(y) => {
            let _ = ui.simulate([iced::Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -*y },
            })]);
        }
        Action::Type(text) => {
            let _ = ui.typewrite(text);
        }
        Action::Key(key) => {
            let _ = ui.tap_key(key.clone());
        }
        Action::Wait(ms) => {
            // Overlays start animating when they are first laid out, which
            // happens on the first event; render a frame before waiting.
            let _ = ui.simulate([iced::Event::Window(iced::window::Event::RedrawRequested(
                iced::time::Instant::now(),
            ))]);
            std::thread::sleep(std::time::Duration::from_millis(*ms));
            let _ = ui.simulate([iced::Event::Window(iced::window::Event::RedrawRequested(
                iced::time::Instant::now(),
            ))]);
        }
    }
}

fn main() {
    let mut pages = Vec::new();
    let mut before = Vec::new();
    let mut live = Vec::new();
    let mut is_live = false;
    let mut size = (1100.0, 820.0);
    let mut suffix = String::new();
    let mut base = None;
    let mut animations = false;
    let mut accent = None;
    let mut setup: Vec<Message> = Vec::new();
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        let action = match arg.as_str() {
            "--click" => Some(Action::Click(args.next().expect("label"))),
            "--at" => Some(Action::At(point(&args.next().expect("X,Y")))),
            "--hover" => Some(Action::Hover(point(&args.next().expect("X,Y")))),
            "--scroll" => Some(Action::Scroll(
                args.next().expect("DY").parse().expect("DY"),
            )),
            "--type" => Some(Action::Type(args.next().expect("text"))),
            "--key" => Some(Action::Key(key(&args.next().expect("key")))),
            "--wait" => Some(Action::Wait(args.next().expect("ms").parse().expect("ms"))),
            "--animations" => {
                animations = true;
                None
            }
            "--live" => {
                is_live = true;
                None
            }
            "--size" => {
                let value = args.next().expect("WxH");
                let (w, h) = value.split_once('x').expect("WxH");
                size = (w.parse().unwrap(), h.parse().unwrap());
                None
            }
            "--base" => {
                let name = args.next().expect("base color");
                base = shadcn_iced::theme::BaseColor::ALL
                    .iter()
                    .copied()
                    .find(|b| b.name() == name);
                None
            }
            "--accent" => {
                let name = args.next().expect("accent");
                accent = shadcn_iced::theme::Accent::ALL
                    .iter()
                    .copied()
                    .find(|a| a.name() == name);
                None
            }
            "--chart" => {
                use shadcn_iced::theme::{Accent, BaseColor, ThemeColor};
                let name = args.next().expect("chart color");
                let color = BaseColor::ALL
                    .iter()
                    .find(|b| b.name() == name)
                    .map(|b| ThemeColor::Base(*b))
                    .or_else(|| {
                        Accent::ALL
                            .iter()
                            .find(|a| a.name() == name)
                            .map(|a| ThemeColor::Accent(*a))
                    });
                setup.push(Message::Chart(color));
                None
            }
            "--radius" => {
                use shadcn_iced::theme::Radius;
                setup.push(Message::Radius(
                    match args.next().expect("radius").as_str() {
                        "none" => Radius::None,
                        "small" => Radius::Small,
                        "medium" => Radius::Medium,
                        "large" => Radius::Large,
                        _ => Radius::Default,
                    },
                ));
                None
            }
            "--menu-color" => {
                use shadcn_iced::theme::MenuColor;
                setup.push(Message::MenuColor(
                    match args.next().expect("menu color").as_str() {
                        "inverted" => MenuColor::Inverted,
                        "translucent" => MenuColor::DefaultTranslucent,
                        "inverted-translucent" => MenuColor::InvertedTranslucent,
                        _ => MenuColor::Default,
                    },
                ));
                None
            }
            "--menu-accent" => {
                use shadcn_iced::theme::MenuAccent;
                setup.push(Message::MenuAccent(
                    match args.next().expect("menu accent").as_str() {
                        "bold" => MenuAccent::Bold,
                        _ => MenuAccent::Subtle,
                    },
                ));
                None
            }
            "--heading" => {
                use gallery::customizer::Heading;
                setup.push(Message::Heading(
                    match args.next().expect("heading").as_str() {
                        "geist" => Heading::Geist,
                        "inter" => Heading::Inter,
                        _ => Heading::Inherit,
                    },
                ));
                None
            }
            "--customize" => {
                setup.push(Message::Customize(true));
                None
            }
            "--suffix" => {
                suffix = args.next().expect("suffix");
                None
            }
            _ => {
                pages.push(arg);
                None
            }
        };

        if let Some(action) = action {
            if is_live {
                live.push(action)
            } else {
                before.push(action)
            }
        }
    }

    // Deterministic screenshots, unless asked to capture animation frames.
    shadcn_iced::animation::set_enabled(animations);

    if pages.is_empty() {
        pages = PAGES.iter().map(|page| page.id.to_owned()).collect();
    }

    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/snapshots");
    std::fs::create_dir_all(&out).unwrap();

    for spec in pages {
        let (id, modes) = match spec.split_once(':') {
            Some((id, "dark")) => (id.to_owned(), vec![Mode::Dark]),
            Some((id, "light")) => (id.to_owned(), vec![Mode::Light]),
            _ => (spec.clone(), vec![Mode::Light, Mode::Dark]),
        };

        // An example app (`dashboard`, `settings`) renders on its own, as
        // on the website, and so do the charts of a chart page.
        let app = APPS
            .iter()
            .find(|page| page.id == id)
            .map(Alone::App)
            .or_else(|| CHARTS.iter().find(|page| page.id == id).map(Alone::Charts));

        let Some(index) = Gallery::page_by_id(&id).or(app.map(|_| 0)) else {
            eprintln!("unknown page: {id}");
            continue;
        };

        for mode in modes {
            let mut gallery = Gallery::new(index, mode);

            if let Some(base) = base {
                let _ = gallery.update(Message::Base(base));
            }

            if accent.is_some() {
                let _ = gallery.update(Message::Accent(accent));
            }

            for message in &setup {
                let _ = gallery.update(message.clone());
            }

            for action in &before {
                let messages: Vec<Message> = {
                    let mut ui =
                        Simulator::with_size(gallery::settings(), size, view(&gallery, app));
                    perform(&mut ui, action);
                    ui.into_messages().collect()
                };

                for message in messages {
                    let _ = gallery.update(message);
                }
            }

            let theme = gallery.theme();
            let mut ui = Simulator::with_size(gallery::settings(), size, view(&gallery, app));

            for action in &live {
                perform(&mut ui, action);
            }

            let snapshot = ui.snapshot(&theme).expect("snapshot");

            let mode = match mode {
                Mode::Light => "light",
                Mode::Dark => "dark",
            };
            let name = format!("{id}{suffix}-{mode}");
            let written = out.join(format!("{name}-vello-cpu.png"));
            let _ = std::fs::remove_file(&written);
            snapshot
                .matches_image(out.join(format!("{name}.png")))
                .expect("write snapshot");
            println!("{}", written.display());
        }
    }
}
