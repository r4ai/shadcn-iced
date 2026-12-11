//! Headless building blocks: they handle behavior and leave the look to the
//! components built on top of them.
pub mod anchored;
pub mod animated_width;
pub mod box_shadow;
pub mod breakpoint;
pub mod composition;
pub mod dashed;
pub mod disclosure;
pub mod focus;
pub mod focus_grid;
pub mod keys;
pub mod labelled;
pub mod layer;
pub mod listbox;
pub mod otp;
pub mod plot;
pub mod pointer;
pub mod pressable;
pub mod questionnaire;
pub mod roving;
pub mod scroll_keys;
pub mod scrollbars;
pub mod split;
pub mod tab;
pub mod toaster;
pub mod track;
pub mod tracked;
pub mod typeset;
pub mod underline;
pub mod wheel;

pub use anchored::{Align, Anchored, Side, anchored};
pub use animated_width::{AnimatedWidth, animated_width};
pub use box_shadow::{BoxShadow, box_shadow};
pub use breakpoint::Breakpoint;
pub use composition::{Composition, composition};
pub use dashed::{DashedBorder, dashed_border};
pub use disclosure::{Disclosure, disclosure};
pub use focus::{Focus, FocusWithin, focus_within};
pub use focus_grid::{FocusGrid, focus_grid};
pub use keys::{Keys, keys};
pub use labelled::{Labelled, labelled};
pub use layer::{Layer, layer};
pub use listbox::Listbox;
pub use otp::Otp;
pub use pressable::{Pressable, pressable};
pub use roving::{Roving, roving};
pub use scroll_keys::{ScrollKeys, scroll_keys};
pub use scrollbars::{Scrollbars, scrollbars};
pub use split::Split;
pub use tab::{TabOrder, tab_order};
pub use track::{Track, track};
pub use tracked::{Tracked, tracked};
pub use typeset::{Typeset, typeset};
pub use underline::{Underline, underline};
pub use wheel::{Wheel, smooth_scroll, wheel};

/// Whether `delay` has passed since `since` at `now`. A delay too long for
/// an [`Instant`](iced::time::Instant) (`Duration::MAX`, for "never") never
/// passes, where `since + delay` would panic.
pub(crate) fn elapsed(
    since: iced::time::Instant,
    delay: iced::time::Duration,
    now: iced::time::Instant,
) -> bool {
    since.checked_add(delay).is_some_and(|at| now >= at)
}

/// Asks for a redraw `delay` after `since`, or none for a delay too long for
/// an [`Instant`](iced::time::Instant), which never passes.
pub(crate) fn redraw_after<Message>(
    shell: &mut iced::advanced::Shell<'_, Message>,
    since: iced::time::Instant,
    delay: iced::time::Duration,
) {
    if let Some(at) = since.checked_add(delay) {
        shell.request_redraw_at(at);
    }
}

#[cfg(test)]
mod tests {
    use iced::time::{Duration, Instant};

    #[test]
    fn a_delay_too_long_for_an_instant_never_passes() {
        let now = Instant::now();

        assert!(super::elapsed(now, Duration::ZERO, now));
        assert!(super::elapsed(
            now,
            Duration::from_millis(5),
            now + Duration::from_millis(5)
        ));
        assert!(!super::elapsed(
            now,
            Duration::from_millis(5),
            now + Duration::from_millis(4)
        ));
        assert!(!super::elapsed(
            now,
            Duration::MAX,
            now + Duration::from_secs(1 << 40)
        ));
    }

    #[test]
    fn a_delay_too_long_for_an_instant_asks_for_no_redraw() {
        use iced::window::RedrawRequest;

        let now = Instant::now();
        let mut messages: Vec<()> = Vec::new();
        let mut shell = iced::advanced::Shell::new(&mut messages);

        super::redraw_after(&mut shell, now, Duration::MAX);
        assert_eq!(shell.redraw_request(), RedrawRequest::Wait);

        super::redraw_after(&mut shell, now, Duration::from_millis(5));
        assert_eq!(
            shell.redraw_request(),
            RedrawRequest::At(now + Duration::from_millis(5))
        );
    }
}
