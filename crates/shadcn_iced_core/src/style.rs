//! Shared style values mirroring Tailwind CSS defaults, as used by shadcn/ui.
use crate::primitive::box_shadow::Layer;
use crate::theme::{Tokens, alpha};

use iced::Renderer;
use iced::Theme;
use iced::{Border, Color, Shadow, Vector, border};

/// Where an item sits in a joined group (button group, toggle group...),
/// which decides its corners.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Position {
    /// A standalone item.
    #[default]
    Alone,
    /// The first item of a group.
    First,
    /// An item in the middle of a group.
    Middle,
    /// The last item of a group.
    Last,
}

impl Position {
    /// Computes the position of the item at `index` in a group of `count`.
    pub fn of(index: usize, count: usize) -> Self {
        match (index, count) {
            (_, 0 | 1) => Position::Alone,
            (0, _) => Position::First,
            (i, n) if i >= n - 1 => Position::Last,
            _ => Position::Middle,
        }
    }

    /// The corner radius of a horizontal group item for the given radius.
    pub fn radius(self, radius: f32) -> border::Radius {
        match self {
            Position::Alone => border::radius(radius),
            Position::First => border::radius(0).top_left(radius).bottom_left(radius),
            Position::Middle => border::radius(0),
            Position::Last => border::radius(0).top_right(radius).bottom_right(radius),
        }
    }

    /// The corner radius of a vertical group item for the given radius.
    pub fn vertical_radius(self, radius: f32) -> border::Radius {
        match self {
            Position::Alone => border::radius(radius),
            Position::First => border::radius(0).top_left(radius).top_right(radius),
            Position::Middle => border::radius(0),
            Position::Last => border::radius(0).bottom_left(radius).bottom_right(radius),
        }
    }
}

/// Font sizes of Tailwind CSS, in logical pixels.
pub mod text {
    /// `text-xs`
    pub const XS: f32 = 12.0;
    /// `text-sm`
    pub const SM: f32 = 14.0;
    /// `text-base`
    pub const BASE: f32 = 16.0;
    /// `text-lg`
    pub const LG: f32 = 18.0;
    /// `text-xl`
    pub const XL: f32 = 20.0;
    /// `text-2xl`
    pub const XL2: f32 = 24.0;
    /// `text-3xl`
    pub const XL3: f32 = 30.0;
    /// `text-4xl`
    pub const XL4: f32 = 36.0;

    /// The line height that Tailwind pairs with a font size, e.g. 20px for
    /// `text-sm` (14px). iced defaults to 1.3 times the size instead.
    pub fn leading(size: f32) -> iced::widget::text::LineHeight {
        let height = match size {
            XS => 16.0,
            SM => 20.0,
            BASE => 24.0,
            LG | XL => 28.0,
            XL2 => 32.0,
            XL3 => 36.0,
            XL4 => 40.0,
            _ => size * 1.5,
        };

        iced::widget::text::LineHeight::Absolute(iced::Pixels(height))
    }
}

/// Tailwind's spacing scale: `spacing(n)` is `n * 0.25rem`.
pub const fn spacing(n: f32) -> f32 {
    n * 4.0
}

/// `shadow-xs`
pub fn shadow_xs() -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.05),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 2.0,
    }
}

/// `shadow-sm`
pub fn shadow_sm() -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.1),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 3.0,
    }
}

/// `shadow-md` as a single shadow, for the styles that take one (such as
/// the menus of iced). Prefer [`SHADOW_MD`] with
/// [`box_shadow`](crate::primitive::box_shadow), which can draw the layers
/// and their spreads.
pub fn shadow_md() -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.1),
        offset: Vector::new(0.0, 4.0),
        blur_radius: 6.0,
    }
}

/// `shadow-lg` as a single shadow. Prefer [`SHADOW_LG`], like
/// [`shadow_md`].
pub fn shadow_lg() -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.1),
        offset: Vector::new(0.0, 10.0),
        blur_radius: 15.0,
    }
}

/// `shadow-md`: `0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1)`,
/// for [`box_shadow`](crate::primitive::box_shadow).
///
/// iced fades shadows out differently from CSS, so the layers are fitted to
/// the opacity of Tailwind's composited layers outside each edge (within a
/// gray level) rather than copied.
pub const SHADOW_MD: &[Layer] = &[
    Layer {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.115),
        offset: Vector::new(0.0, 3.75),
        blur_radius: 6.75,
        spread: -1.25,
    },
    Layer {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.135),
        offset: Vector::new(0.0, 2.25),
        blur_radius: 3.0,
        spread: -1.75,
    },
];

/// `shadow-lg`: `0 10px 15px -3px rgb(0 0 0 / 0.1), 0 4px 6px -4px rgb(0 0 0 / 0.1)`,
/// fitted like [`SHADOW_MD`].
pub const SHADOW_LG: &[Layer] = &[
    Layer {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.12),
        offset: Vector::new(0.0, 10.0),
        blur_radius: 18.5,
        spread: -5.25,
    },
    Layer {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.13),
        offset: Vector::new(0.0, 4.25),
        blur_radius: 5.75,
        spread: -3.75,
    },
];

/// The focus ring of shadcn/ui (`focus-visible:ring-[3px] ring-ring/50`),
/// approximated with a soft shadow since iced has no outline.
pub fn focus_ring(tokens: &Tokens) -> Shadow {
    Shadow {
        color: alpha(tokens.palette.ring, 0.5),
        offset: Vector::ZERO,
        blur_radius: 6.0,
    }
}

/// The focus ring as an outset [`Ring`](crate::primitive::focus::Ring)
/// (`ring-[3px] ring-ring/50`) around a control of the given radius.
pub fn ring(
    tokens: &Tokens,
    radius: impl Into<iced::border::Radius>,
) -> crate::primitive::focus::Ring {
    crate::primitive::focus::Ring {
        color: alpha(tokens.palette.ring, 0.5),
        width: 3.0,
        radius: radius.into(),
    }
}

/// The `focus-visible` style of a bordered control of the given radius
/// (`focus-visible:border-ring focus-visible:ring-3
/// focus-visible:ring-ring/50`), e.g. for
/// [`Anchored::focus_ring`](crate::primitive::Anchored::focus_ring).
pub fn focus_visible(tokens: &Tokens, radius: f32) -> crate::primitive::focus::Style {
    crate::primitive::focus::Style {
        border: border(tokens.palette.ring, radius),
        ring: Some(ring(tokens, radius)),
        ..crate::primitive::focus::Style::default()
    }
}

/// The ring of an invalid control as an outset ring
/// (`ring-destructive/20`, `/40` in dark mode).
pub fn invalid_outset_ring(tokens: &Tokens, radius: f32) -> crate::primitive::focus::Ring {
    crate::primitive::focus::Ring {
        color: alpha(
            tokens.palette.destructive,
            if tokens.is_dark() { 0.4 } else { 0.2 },
        ),
        width: 3.0,
        radius: radius.into(),
    }
}

/// The ring of an invalid control (`aria-invalid:ring-destructive/20`).
pub fn invalid_ring(tokens: &Tokens) -> Shadow {
    Shadow {
        color: alpha(
            tokens.palette.destructive,
            if tokens.is_dark() { 0.4 } else { 0.2 },
        ),
        offset: Vector::ZERO,
        blur_radius: 6.0,
    }
}

/// A 1px border of the given color and radius.
pub fn border(color: Color, radius: f32) -> Border {
    Border {
        color,
        width: 1.0,
        radius: border::radius(radius),
    }
}

/// A rounded border without stroke.
pub fn rounded(radius: f32) -> Border {
    Border {
        color: Color::TRANSPARENT,
        width: 0.0,
        radius: border::radius(radius),
    }
}

/// `opacity-50`, applied to disabled controls.
pub const DISABLED_OPACITY: f32 = 0.5;

/// `ring-1 ring-foreground/10`, the hairline outline of Nova's cards,
/// dialogs and popovers, as a 1px border of the given radius.
pub fn ring_border(tokens: &Tokens, radius: f32) -> Border {
    border(alpha(tokens.palette.foreground, 0.1), radius)
}
