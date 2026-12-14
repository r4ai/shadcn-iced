//! Design tokens ported from shadcn/ui and their bridge to [`iced::Theme`].
//!
//! shadcn/ui describes its look with a set of CSS variables (`--background`,
//! `--primary`, `--ring`, `--radius`, ...). This module mirrors them as a
//! [`Palette`] plus a radius, bundled together as [`Tokens`].
//!
//! Build an [`iced::Theme`] with [`Config`] and use it as your application
//! theme. Components then read the tokens back with [`tokens`]:
//!
//! ```no_run
//! use shadcn_iced_core::theme::{self, Accent, Mode};
//!
//! let theme: iced::Theme = theme::zinc(Mode::Dark).accent(Accent::Blue).build();
//! let tokens = theme::tokens(&theme);
//! assert!(tokens.is_dark());
//! ```
//!
//! Plain iced themes (e.g. [`iced::Theme::Dracula`]) are supported too: their
//! tokens are derived from the extended palette.
mod presets;

pub use presets::{ACCENT_COLORS, BASE_COLORS};

use iced::theme::palette::{Extended, Pair};
use iced::{Color, Theme};

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, LazyLock, RwLock};

/// Creates an opaque [`Color`] from 8-bit channels.
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

/// Creates a [`Color`] from 8-bit channels and an alpha in `0.0..=1.0`.
pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba8(r, g, b, a)
}

/// The color tokens of shadcn/ui, one field per CSS variable.
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub background: Color,
    pub foreground: Color,
    pub card: Color,
    pub card_foreground: Color,
    pub popover: Color,
    pub popover_foreground: Color,
    pub primary: Color,
    pub primary_foreground: Color,
    pub secondary: Color,
    pub secondary_foreground: Color,
    pub muted: Color,
    pub muted_foreground: Color,
    pub accent: Color,
    pub accent_foreground: Color,
    pub destructive: Color,
    pub border: Color,
    pub input: Color,
    pub ring: Color,
    pub sidebar: Color,
    pub sidebar_foreground: Color,
    pub sidebar_primary: Color,
    pub sidebar_primary_foreground: Color,
    pub sidebar_accent: Color,
    pub sidebar_accent_foreground: Color,
    pub sidebar_border: Color,
    pub sidebar_ring: Color,
    pub chart: [Color; 5],
}

/// A partial [`Palette`], used by the accent color presets.
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PaletteOverrides {
    pub background: Option<Color>,
    pub foreground: Option<Color>,
    pub card: Option<Color>,
    pub card_foreground: Option<Color>,
    pub popover: Option<Color>,
    pub popover_foreground: Option<Color>,
    pub primary: Option<Color>,
    pub primary_foreground: Option<Color>,
    pub secondary: Option<Color>,
    pub secondary_foreground: Option<Color>,
    pub muted: Option<Color>,
    pub muted_foreground: Option<Color>,
    pub accent: Option<Color>,
    pub accent_foreground: Option<Color>,
    pub destructive: Option<Color>,
    pub border: Option<Color>,
    pub input: Option<Color>,
    pub ring: Option<Color>,
    pub sidebar: Option<Color>,
    pub sidebar_foreground: Option<Color>,
    pub sidebar_primary: Option<Color>,
    pub sidebar_primary_foreground: Option<Color>,
    pub sidebar_accent: Option<Color>,
    pub sidebar_accent_foreground: Option<Color>,
    pub sidebar_border: Option<Color>,
    pub sidebar_ring: Option<Color>,
    pub chart: Option<[Color; 5]>,
}

impl Palette {
    /// Applies a function to every color of the palette.
    pub fn map(mut self, f: impl Fn(Color) -> Color) -> Self {
        macro_rules! map {
            ($($field:ident),*) => {
                $(self.$field = f(self.$field);)*
            };
        }

        map!(
            background,
            foreground,
            card,
            card_foreground,
            popover,
            popover_foreground,
            primary,
            primary_foreground,
            secondary,
            secondary_foreground,
            muted,
            muted_foreground,
            accent,
            accent_foreground,
            destructive,
            border,
            input,
            ring,
            sidebar,
            sidebar_foreground,
            sidebar_primary,
            sidebar_primary_foreground,
            sidebar_accent,
            sidebar_accent_foreground,
            sidebar_border,
            sidebar_ring
        );

        self.chart = self.chart.map(f);
        self
    }

    /// Applies the given overrides on top of this palette.
    pub fn apply(mut self, o: &PaletteOverrides) -> Self {
        macro_rules! apply {
            ($($field:ident),*) => {
                $(if let Some(value) = o.$field { self.$field = value; })*
            };
        }

        apply!(
            background,
            foreground,
            card,
            card_foreground,
            popover,
            popover_foreground,
            primary,
            primary_foreground,
            secondary,
            secondary_foreground,
            muted,
            muted_foreground,
            accent,
            accent_foreground,
            destructive,
            border,
            input,
            ring,
            sidebar,
            sidebar_foreground,
            sidebar_primary,
            sidebar_primary_foreground,
            sidebar_accent,
            sidebar_accent_foreground,
            sidebar_border,
            sidebar_ring,
            chart
        );

        self
    }
}

/// Whether a theme is light or dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Mode {
    /// A light theme.
    #[default]
    Light,
    /// A dark theme.
    Dark,
}

impl Mode {
    /// Returns the opposite mode.
    pub fn toggle(self) -> Self {
        match self {
            Mode::Light => Mode::Dark,
            Mode::Dark => Mode::Light,
        }
    }
}

/// The full set of design tokens a component needs to style itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    /// The color tokens.
    pub palette: Palette,
    /// The base radius (`--radius`), in logical pixels. shadcn/ui's default
    /// is `0.625rem`, i.e. `10.0`.
    pub radius: f32,
    /// Whether the tokens describe a light or a dark theme.
    pub mode: Mode,
    /// The colors of menus (`menuColor`). See [`Tokens::menu`].
    pub menu: Menu,
}

/// The colors of menus (dropdown and context menus, menubars, selects and
/// comboboxes), which shadcn/ui can invert or make translucent
/// (`menuColor`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Menu {
    /// The palette of menu surfaces: the theme palette, or the palette of
    /// the opposite mode when menus are inverted.
    pub palette: Palette,
    /// The mode of [`Menu::palette`].
    pub mode: Mode,
    /// Whether menus are translucent (`bg-popover/70`, items highlighted
    /// with `bg-foreground/10`).
    pub translucent: bool,
}

impl Menu {
    /// Opaque menus using the given palette.
    pub fn new(palette: Palette, mode: Mode) -> Self {
        Self {
            palette,
            mode,
            translucent: false,
        }
    }
}

impl Tokens {
    /// Creates tokens whose menus use the same palette.
    pub fn new(palette: Palette, radius: f32, mode: Mode) -> Self {
        Self {
            palette,
            radius,
            mode,
            menu: Menu::new(palette, mode),
        }
    }

    /// The tokens to style a menu surface with: the menu palette and mode
    /// (see [`Menu`]).
    pub fn menu(&self) -> Tokens {
        Tokens {
            palette: self.menu.palette,
            mode: self.menu.mode,
            ..*self
        }
    }

    /// The default radius of shadcn/ui (`0.625rem`).
    pub const DEFAULT_RADIUS: f32 = 10.0;

    /// Returns `true` if the tokens describe a dark theme.
    pub fn is_dark(&self) -> bool {
        self.mode == Mode::Dark
    }

    /// `--radius-sm`: `radius * 0.6`.
    pub fn radius_sm(&self) -> f32 {
        self.radius * 0.6
    }

    /// `--radius-md`: `radius * 0.8`.
    pub fn radius_md(&self) -> f32 {
        self.radius * 0.8
    }

    /// `--radius-lg`: `radius`.
    pub fn radius_lg(&self) -> f32 {
        self.radius
    }

    /// `--radius-xl`: `radius * 1.4`.
    pub fn radius_xl(&self) -> f32 {
        self.radius * 1.4
    }

    /// `--radius-2xl`: `radius * 1.8`.
    pub fn radius_2xl(&self) -> f32 {
        self.radius * 1.8
    }

    /// `--radius-3xl`: `radius * 2.2`.
    pub fn radius_3xl(&self) -> f32 {
        self.radius * 2.2
    }

    /// `--radius-4xl`: `radius * 2.6`.
    pub fn radius_4xl(&self) -> f32 {
        self.radius * 2.6
    }
}

/// The base colors of shadcn/ui.
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BaseColor {
    #[default]
    Neutral,
    Stone,
    Zinc,
    Mauve,
    Olive,
    Mist,
    Taupe,
}

impl BaseColor {
    /// Every base color.
    pub const ALL: &'static [Self] = &[
        Self::Neutral,
        Self::Stone,
        Self::Zinc,
        Self::Mauve,
        Self::Olive,
        Self::Mist,
        Self::Taupe,
    ];

    /// The lowercase name of the base color, as used by shadcn/ui.
    pub fn name(self) -> &'static str {
        BASE_COLORS[self as usize].0
    }

    /// The palette of the base color in the given mode.
    pub fn palette(self, mode: Mode) -> Palette {
        let (_, light, dark) = BASE_COLORS[self as usize];

        match mode {
            Mode::Light => light,
            Mode::Dark => dark,
        }
    }
}

impl std::fmt::Display for BaseColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = self.name();
        let mut chars = name.chars();
        if let Some(first) = chars.next() {
            write!(f, "{}{}", first.to_ascii_uppercase(), chars.as_str())?;
        }
        Ok(())
    }
}

/// The accent colors of shadcn/ui, applied on top of a [`BaseColor`].
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Accent {
    Amber,
    Blue,
    Cyan,
    Emerald,
    Fuchsia,
    Green,
    Indigo,
    Lime,
    Orange,
    Pink,
    Purple,
    Red,
    Rose,
    Sky,
    Teal,
    Violet,
    Yellow,
}

impl Accent {
    /// Every accent color.
    pub const ALL: &'static [Self] = &[
        Self::Amber,
        Self::Blue,
        Self::Cyan,
        Self::Emerald,
        Self::Fuchsia,
        Self::Green,
        Self::Indigo,
        Self::Lime,
        Self::Orange,
        Self::Pink,
        Self::Purple,
        Self::Red,
        Self::Rose,
        Self::Sky,
        Self::Teal,
        Self::Violet,
        Self::Yellow,
    ];

    /// The lowercase name of the accent color, as used by shadcn/ui.
    pub fn name(self) -> &'static str {
        ACCENT_COLORS[self as usize].0
    }

    /// The overrides of the accent color in the given mode.
    pub fn overrides(self, mode: Mode) -> PaletteOverrides {
        let (_, light, dark) = ACCENT_COLORS[self as usize];

        match mode {
            Mode::Light => light,
            Mode::Dark => dark,
        }
    }
}

impl std::fmt::Display for Accent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = self.name();
        let mut chars = name.chars();
        if let Some(first) = chars.next() {
            write!(f, "{}{}", first.to_ascii_uppercase(), chars.as_str())?;
        }
        Ok(())
    }
}

/// A color theme of shadcn/ui: a base color or an accent color. Used to
/// pick the chart colors (`chartColor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeColor {
    /// A base color.
    Base(BaseColor),
    /// An accent color.
    Accent(Accent),
}

impl From<BaseColor> for ThemeColor {
    fn from(base: BaseColor) -> Self {
        Self::Base(base)
    }
}

impl From<Accent> for ThemeColor {
    fn from(accent: Accent) -> Self {
        Self::Accent(accent)
    }
}

impl ThemeColor {
    /// The chart colors (`--chart-1` … `--chart-5`) of the theme, on top of
    /// the given base color.
    pub fn chart(self, base: BaseColor, mode: Mode) -> [Color; 5] {
        match self {
            ThemeColor::Base(base) => base.palette(mode).chart,
            ThemeColor::Accent(accent) => accent
                .overrides(mode)
                .chart
                .unwrap_or(base.palette(mode).chart),
        }
    }
}

impl std::fmt::Display for ThemeColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThemeColor::Base(base) => base.fmt(f),
            ThemeColor::Accent(accent) => accent.fmt(f),
        }
    }
}

/// How menu items are highlighted (`menuAccent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MenuAccent {
    /// With the `accent` color.
    #[default]
    Subtle,
    /// With the `primary` color: `--accent` becomes `--primary`.
    Bold,
}

/// How menus are colored (`menuColor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MenuColor {
    /// Like popovers.
    #[default]
    Default,
    /// With the palette of the opposite mode (dark menus in a light theme).
    Inverted,
    /// Translucent.
    DefaultTranslucent,
    /// Inverted and translucent.
    InvertedTranslucent,
}

impl MenuColor {
    /// Every menu color.
    pub const ALL: &'static [Self] = &[
        Self::Default,
        Self::Inverted,
        Self::DefaultTranslucent,
        Self::InvertedTranslucent,
    ];

    /// Whether menus use the palette of the opposite mode.
    pub fn is_inverted(self) -> bool {
        matches!(self, Self::Inverted | Self::InvertedTranslucent)
    }

    /// Whether menus are translucent.
    pub fn is_translucent(self) -> bool {
        matches!(self, Self::DefaultTranslucent | Self::InvertedTranslucent)
    }
}

impl std::fmt::Display for MenuColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Default => "Default",
            Self::Inverted => "Inverted",
            Self::DefaultTranslucent => "Default Translucent",
            Self::InvertedTranslucent => "Inverted Translucent",
        })
    }
}

/// The radius presets of shadcn/ui (`radius`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Radius {
    /// The radius of the theme (`0.625rem`).
    #[default]
    Default,
    /// `0`
    None,
    /// `0.45rem`
    Small,
    /// `0.625rem`
    Medium,
    /// `0.875rem`
    Large,
}

impl Radius {
    /// Every radius preset.
    pub const ALL: &'static [Self] = &[
        Self::Default,
        Self::None,
        Self::Small,
        Self::Medium,
        Self::Large,
    ];

    /// The radius in logical pixels.
    pub fn value(self) -> f32 {
        match self {
            Radius::Default | Radius::Medium => Tokens::DEFAULT_RADIUS,
            Radius::None => 0.0,
            Radius::Small => 7.2,
            Radius::Large => 14.0,
        }
    }
}

impl From<Radius> for f32 {
    fn from(radius: Radius) -> Self {
        radius.value()
    }
}

impl std::fmt::Display for Radius {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Radius::Default => "Default",
            Radius::None => "None",
            Radius::Small => "Small",
            Radius::Medium => "Medium",
            Radius::Large => "Large",
        })
    }
}

/// A builder for an [`iced::Theme`] carrying shadcn/ui [`Tokens`].
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    name: Option<String>,
    base: BaseColor,
    accent: Option<Accent>,
    chart: Option<ThemeColor>,
    menu_accent: MenuAccent,
    menu_color: MenuColor,
    tokens: Tokens,
    /// The menus of the tokens of [`Config::from_tokens`], kept until a
    /// setting of the menus or of the colors changes.
    menu: Option<Menu>,
    /// The palette of [`Config::from_tokens`], which the color settings
    /// apply to instead of the palette of the base color.
    custom: Option<Palette>,
    /// The menus of [`Config::from_tokens`], whose palette inverted menus
    /// take when it is in the other mode.
    custom_menu: Option<Menu>,
    /// The opacity of the colors iced's widgets take from the theme and
    /// the tokens do not have (`success`, `warning`), for [`faded`].
    opacity: f32,
}

/// The default light theme (`neutral`).
pub fn light() -> Config {
    Config::new(BaseColor::Neutral, Mode::Light)
}

/// The default dark theme (`neutral`).
pub fn dark() -> Config {
    Config::new(BaseColor::Neutral, Mode::Dark)
}

macro_rules! base_fns {
    ($($fn:ident => $base:ident),*) => {
        $(
            #[doc = concat!("A theme using the `", stringify!($fn), "` base color.")]
            pub fn $fn(mode: Mode) -> Config {
                Config::new(BaseColor::$base, mode)
            }
        )*
    };
}

base_fns!(
    neutral => Neutral,
    stone => Stone,
    zinc => Zinc,
    mauve => Mauve,
    olive => Olive,
    mist => Mist,
    taupe => Taupe
);

impl Config {
    /// Creates a theme from a base color and a mode.
    pub fn new(base: BaseColor, mode: Mode) -> Self {
        Self {
            name: None,
            base,
            accent: None,
            chart: None,
            menu_accent: MenuAccent::Subtle,
            menu_color: MenuColor::Default,
            tokens: Tokens::new(base.palette(mode), Tokens::DEFAULT_RADIUS, mode),
            menu: None,
            custom: None,
            custom_menu: None,
            opacity: 1.0,
        }
    }

    /// Creates a theme from arbitrary tokens.
    ///
    /// Its menus are those of the tokens. With [`Config::menu_color`],
    /// inverted menus take the palette of the menus of the tokens if it is
    /// in the other mode, else the palette of the `neutral` base color in
    /// the other mode, as the other mode of an arbitrary palette is not
    /// known.
    pub fn from_tokens(name: impl Into<String>, tokens: Tokens) -> Self {
        Self {
            name: Some(name.into()),
            base: BaseColor::Neutral,
            accent: None,
            chart: None,
            menu_accent: MenuAccent::Subtle,
            menu_color: MenuColor::Default,
            tokens,
            menu: Some(tokens.menu),
            custom: Some(tokens.palette),
            custom_menu: Some(tokens.menu),
            opacity: 1.0,
        }
    }

    /// Applies an accent color (`theme`).
    ///
    /// Like the other color settings, this recomputes the palette: call
    /// [`Config::palette`] last.
    pub fn accent(mut self, accent: Accent) -> Self {
        self.accent = Some(accent);
        self.recompute()
    }

    /// Applies an accent color, or none.
    pub fn accent_maybe(mut self, accent: Option<Accent>) -> Self {
        self.accent = accent;
        self.recompute()
    }

    /// Takes the chart colors from another theme (`chartColor`). By
    /// default, they come from the accent color or the base color.
    ///
    /// Like the other color settings, this recomputes the palette: call
    /// [`Config::palette`] last.
    pub fn chart_color(mut self, color: impl Into<ThemeColor>) -> Self {
        self.chart = Some(color.into());
        self.recompute()
    }

    /// Sets how menu items are highlighted (`menuAccent`).
    ///
    /// Like the other color settings, this recomputes the palette: call
    /// [`Config::palette`] last.
    pub fn menu_accent(mut self, accent: MenuAccent) -> Self {
        self.menu_accent = accent;
        self.recompute()
    }

    /// Sets how menus are colored (`menuColor`).
    ///
    /// Inverted menus take the palette of the base color in the other
    /// mode (with the accent and the other color settings): the changes
    /// of [`Config::palette`] apply to the palette of the theme only. See
    /// [`Config::from_tokens`] for the menus of a theme made from tokens.
    pub fn menu_color(mut self, color: MenuColor) -> Self {
        self.menu_color = color;
        self.menu = None;
        self
    }

    /// Sets the base radius (`--radius`) in logical pixels.
    pub fn radius(mut self, radius: f32) -> Self {
        self.tokens.radius = radius;
        self
    }

    /// Sets the base radius to one of shadcn/ui's [`Radius`] presets.
    pub fn radius_preset(self, radius: Radius) -> Self {
        self.radius(radius.value())
    }

    /// The palette of the configured colors in the given mode.
    fn compute(&self, mode: Mode) -> Palette {
        let mut palette = match self.custom {
            Some(custom) if mode == self.tokens.mode => custom,
            _ => match self.custom_menu {
                Some(menu) if menu.mode == mode => menu.palette,
                _ => self.base.palette(mode),
            },
        };

        if let Some(accent) = self.accent {
            palette = palette.apply(&accent.overrides(mode));
        }

        if let Some(chart) = self.chart {
            palette.chart = chart.chart(self.base, mode);
        }

        if self.menu_accent == MenuAccent::Bold {
            palette.accent = palette.primary;
            palette.accent_foreground = palette.primary_foreground;
        }

        palette
    }

    fn recompute(mut self) -> Self {
        self.tokens.palette = self.compute(self.tokens.mode);
        self.menu = None;
        self
    }

    /// Sets the display name of the theme.
    ///
    /// Themes are identified by name: two different configurations must not
    /// share a name. By default, a unique name is derived from the tokens.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Customizes the palette.
    ///
    /// Call it after the color settings ([`Config::accent`],
    /// [`Config::chart_color`], [`Config::menu_accent`]): they recompute the
    /// palette, without its changes.
    pub fn palette(mut self, f: impl FnOnce(&mut Palette)) -> Self {
        let before = self.tokens.palette;
        f(&mut self.tokens.palette);

        // Menus of the palette of the theme follow it.
        if let Some(menu) = &mut self.menu
            && menu.palette == before
        {
            menu.palette = self.tokens.palette;
        }

        self
    }

    /// Returns the tokens of the configuration.
    pub fn tokens(&self) -> Tokens {
        let mut tokens = self.tokens;
        let mode = tokens.mode;

        if let Some(menu) = self.menu {
            tokens.menu = menu;
            return tokens;
        }

        tokens.menu = if self.menu_color.is_inverted() {
            let mode = match mode {
                Mode::Light => Mode::Dark,
                Mode::Dark => Mode::Light,
            };

            Menu::new(self.compute(mode), mode)
        } else {
            Menu::new(tokens.palette, mode)
        };
        tokens.menu.translucent = self.menu_color.is_translucent();

        tokens
    }

    /// Builds the [`iced::Theme`].
    ///
    /// The tokens are registered globally under the theme name so that
    /// [`tokens`] can retrieve them later. The extended palette of the theme
    /// is derived from the tokens too, so built-in iced widgets blend in.
    pub fn build(self) -> Theme {
        let tokens = self.tokens();
        let name = self.name.clone().unwrap_or_else(|| self.default_name());

        let _ = REGISTRY
            .write()
            .map(|mut registry| registry.insert(name.clone(), tokens));

        let p = tokens.palette;
        let base = iced::theme::Palette {
            background: p.background,
            text: p.foreground,
            primary: p.primary,
            success: alpha(rgb(0x16, 0xa3, 0x4a), self.opacity),
            warning: alpha(rgb(0xf5, 0x9e, 0x0b), self.opacity),
            danger: p.destructive,
        };

        Theme::custom_with_fn(name, base, move |base| extended(base, &tokens))
    }

    fn default_name(&self) -> String {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        format!("{:?}", self.tokens()).hash(&mut hasher);

        let mode = match self.tokens.mode {
            Mode::Light => "Light",
            Mode::Dark => "Dark",
        };

        match self.accent {
            Some(accent) => format!(
                "{} {accent} {mode} #{:08x}",
                self.base,
                hasher.finish() as u32
            ),
            None => {
                format!("{} {mode} #{:08x}", self.base, hasher.finish() as u32)
            }
        }
    }
}

impl From<Config> for Theme {
    fn from(config: Config) -> Self {
        config.build()
    }
}

static REGISTRY: LazyLock<RwLock<HashMap<String, Tokens>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// The number of themes whose tokens [`tokens`] remembers: a fading
/// widget switches between its theme and a faded copy on every frame.
const RECENT: usize = 4;

thread_local! {
    /// The themes [`tokens`] looked up last, the most recent first.
    static LAST: std::cell::RefCell<Vec<(Arc<iced::theme::Custom>, Tokens)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// The faded copies of each theme, by name and opacity level.
    static FADED: std::cell::RefCell<HashMap<String, HashMap<u32, Theme>>> =
        std::cell::RefCell::new(HashMap::new());
}

/// The number of opacity levels faded themes are quantized to.
const FADE_STEPS: f32 = 24.0;

/// Returns a copy of the theme whose colors are multiplied by `opacity`, or
/// `None` if the opacity is (almost) 1 or `NaN`. Used to fade widgets in and out.
///
/// Faded themes are cached per opacity level.
pub fn faded(theme: &Theme, opacity: f32) -> Option<Theme> {
    // A `NaN` opacity is no fading.
    if opacity.is_nan() {
        return None;
    }

    let step = (opacity.clamp(0.0, 1.0) * FADE_STEPS).round() as u32;

    if step as f32 >= FADE_STEPS {
        return None;
    }

    let name = iced::theme::Base::name(theme);

    if let Some(theme) = FADED.with_borrow(|cache| {
        cache
            .get(name)
            .and_then(|levels| levels.get(&step))
            .cloned()
    }) {
        return Some(theme);
    }

    let mut tokens = tokens(theme);
    let opacity = step as f32 / FADE_STEPS;
    tokens.palette = tokens.palette.map(|color| alpha(color, opacity));
    // Menus have a palette of their own (inverted menus, of the other mode).
    tokens.menu.palette = tokens.menu.palette.map(|color| alpha(color, opacity));

    let faded = Config {
        opacity,
        ..Config::from_tokens(format!("{name} ~{step}"), tokens)
    }
    .build();

    FADED.with_borrow_mut(|cache| {
        // Themes are rebuilt when customized; keep the cache bounded.
        if cache.values().map(HashMap::len).sum::<usize>() > 512 {
            cache.clear();
        }

        cache
            .entry(name.to_owned())
            .or_default()
            .insert(step, faded.clone());
    });

    Some(faded)
}

/// Returns the [`Tokens`] of the given theme.
///
/// Themes created with [`Config::build`] return their exact tokens. Any other
/// theme gets tokens derived from its extended palette.
pub fn tokens(theme: &Theme) -> Tokens {
    if let Theme::Custom(custom) = theme {
        let cached = LAST.with_borrow(|last| {
            last.iter()
                .find_map(|(theme, tokens)| Arc::ptr_eq(theme, custom).then_some(*tokens))
        });

        if let Some(tokens) = cached {
            return tokens;
        }

        let registered = REGISTRY
            .read()
            .ok()
            .and_then(|registry| registry.get(&custom.to_string()).copied());

        if let Some(tokens) = registered {
            LAST.with_borrow_mut(|last| {
                last.truncate(RECENT - 1);
                last.insert(0, (custom.clone(), tokens));
            });

            return tokens;
        }
    }

    derive(theme.extended_palette())
}

fn extended(base: iced::theme::Palette, tokens: &Tokens) -> Extended {
    let p = &tokens.palette;
    let mut extended = Extended::generate(base);

    let pair = |color, text| Pair { color, text };

    extended.background.base = pair(p.background, p.foreground);
    extended.background.weakest = pair(p.card, p.card_foreground);
    extended.background.weaker = pair(p.muted, p.foreground);
    extended.background.weak = pair(p.accent, p.accent_foreground);
    extended.background.neutral = pair(p.border, p.foreground);
    extended.background.strong = pair(p.input, p.foreground);
    extended.background.stronger = pair(p.ring, p.foreground);
    extended.background.strongest = pair(p.muted_foreground, p.background);

    extended.primary.base = pair(p.primary, p.primary_foreground);
    extended.primary.weak = pair(mix(p.primary, p.background, 0.4), p.primary_foreground);
    extended.primary.strong = pair(mix(p.primary, p.background, 0.1), p.primary_foreground);

    extended.secondary.base = pair(p.secondary, p.secondary_foreground);
    extended.secondary.weak = pair(p.muted, p.muted_foreground);
    extended.secondary.strong = pair(p.accent, p.accent_foreground);

    extended.danger.base = pair(p.destructive, Color::WHITE);
    extended.is_dark = tokens.is_dark();

    extended
}

fn derive(extended: &Extended) -> Tokens {
    let background = extended.background.base.color;
    let foreground = extended.background.base.text;
    let muted_foreground = mix(foreground, background, 0.45);
    let primary = extended.primary.base;
    let secondary = extended.background.weak;

    Tokens::new(
        Palette {
            background,
            foreground,
            card: background,
            card_foreground: foreground,
            popover: background,
            popover_foreground: foreground,
            primary: primary.color,
            primary_foreground: primary.text,
            secondary: secondary.color,
            secondary_foreground: secondary.text,
            muted: secondary.color,
            muted_foreground,
            accent: secondary.color,
            accent_foreground: secondary.text,
            destructive: extended.danger.base.color,
            border: extended.background.strong.color,
            input: extended.background.strong.color,
            ring: mix(primary.color, background, 0.5),
            sidebar: extended.background.weakest.color,
            sidebar_foreground: foreground,
            sidebar_primary: primary.color,
            sidebar_primary_foreground: primary.text,
            sidebar_accent: secondary.color,
            sidebar_accent_foreground: secondary.text,
            sidebar_border: extended.background.strong.color,
            sidebar_ring: mix(primary.color, background, 0.5),
            chart: [
                primary.color,
                extended.success.base.color,
                extended.warning.base.color,
                extended.danger.base.color,
                extended.secondary.base.color,
            ],
        },
        Tokens::DEFAULT_RADIUS,
        if extended.is_dark {
            Mode::Dark
        } else {
            Mode::Light
        },
    )
}

/// Linearly mixes two colors in sRGB space. `factor` is the weight of `b`.
pub fn mix(a: Color, b: Color, factor: f32) -> Color {
    let inv = 1.0 - factor;

    Color {
        r: a.r * inv + b.r * factor,
        g: a.g * inv + b.g * factor,
        b: a.b * inv + b.b * factor,
        a: a.a * inv + b.a * factor,
    }
}

/// Returns the color with its alpha multiplied by `alpha`, like Tailwind's
/// `bg-primary/90` syntax.
pub fn alpha(color: Color, alpha: f32) -> Color {
    Color {
        a: color.a * alpha,
        ..color
    }
}

/// Composites `top` over `bottom`, returning an opaque result if `bottom` is
/// opaque.
pub fn over(top: Color, bottom: Color) -> Color {
    let a = top.a + bottom.a * (1.0 - top.a);

    if a <= 0.0 {
        return Color::TRANSPARENT;
    }

    let blend = |t: f32, b: f32| (t * top.a + b * bottom.a * (1.0 - top.a)) / a;

    Color {
        r: blend(top.r, bottom.r),
        g: blend(top.g, bottom.g),
        b: blend(top.b, bottom.b),
        a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registered_tokens_round_trip() {
        let config = zinc(Mode::Dark).accent(Accent::Blue).radius(6.0);
        let expected = config.tokens();
        let theme = config.build();

        assert_eq!(tokens(&theme), expected);
        assert_eq!(tokens(&theme), expected);
    }

    #[test]
    fn builtin_themes_derive_tokens() {
        let tokens = tokens(&Theme::Dark);

        assert!(tokens.is_dark());
        assert_eq!(
            tokens.palette.background,
            Theme::Dark.extended_palette().background.base.color
        );
    }

    #[test]
    fn names_are_unique_per_tokens() {
        let a = light().build();
        let b = light().radius(4.0).build();

        assert_ne!(a.to_string(), b.to_string());
        assert_eq!(tokens(&b).radius, 4.0);
    }

    #[test]
    fn create_options() {
        let tokens = light()
            .accent(Accent::Blue)
            .chart_color(Accent::Rose)
            .menu_accent(MenuAccent::Bold)
            .menu_color(MenuColor::InvertedTranslucent)
            .radius_preset(Radius::Large)
            .tokens();

        assert_eq!(
            tokens.palette.chart,
            ThemeColor::Accent(Accent::Rose).chart(BaseColor::Neutral, Mode::Light)
        );
        assert_eq!(tokens.palette.accent, tokens.palette.primary);
        assert_eq!(tokens.radius, 14.0);
        assert_eq!(tokens.menu.mode, Mode::Dark);
        assert!(tokens.menu.translucent);
        assert!(tokens.menu().is_dark());
        assert_eq!(tokens.menu.palette.accent, tokens.menu.palette.primary);

        let theme = light().menu_color(MenuColor::Inverted).build();
        assert_eq!(super::tokens(&theme).menu.mode, Mode::Dark);
    }

    #[test]
    fn from_tokens_keeps_the_menus() {
        let original = light().menu_color(MenuColor::InvertedTranslucent).tokens();
        let tokens = Config::from_tokens("from tokens keeps the menus", original).tokens();

        assert_eq!(tokens, original);

        // Menus of the palette follow it; a menu setting replaces them.
        let plain = light().tokens();
        let edited = Config::from_tokens("edited", plain)
            .palette(|palette| palette.popover = Color::BLACK)
            .tokens();
        assert_eq!(edited.menu.palette.popover, Color::BLACK);

        let inverted = Config::from_tokens("inverted", original)
            .menu_color(MenuColor::Default)
            .tokens();
        assert!(!inverted.menu.translucent);
        assert_eq!(inverted.menu.mode, Mode::Light);
    }

    #[test]
    fn inverted_menus_of_from_tokens_keep_a_palette_of_the_other_mode() {
        let mut brand = dark().tokens().palette;
        brand.popover = Color::from_rgb(0.1, 0.2, 0.3);
        let mut tokens = light().tokens();
        tokens.menu = Menu::new(brand, Mode::Dark);

        let inverted = Config::from_tokens("inverted brand menus", tokens)
            .menu_color(MenuColor::InvertedTranslucent)
            .tokens();
        assert_eq!(inverted.menu.mode, Mode::Dark);
        assert_eq!(inverted.menu.palette, brand);
        assert!(inverted.menu.translucent);

        // Without a palette of the other mode, that of the base color.
        let plain = Config::from_tokens("inverted plain menus", light().tokens())
            .menu_color(MenuColor::Inverted)
            .tokens();
        assert_eq!(plain.menu.mode, Mode::Dark);
        assert_eq!(plain.menu.palette, BaseColor::Neutral.palette(Mode::Dark));
    }

    #[test]
    fn faded_themes_fade_their_menus() {
        let theme = light()
            .name("faded themes fade their menus")
            .menu_color(MenuColor::InvertedTranslucent)
            .build();
        let faded = faded(&theme, 0.5).expect("a faded theme");
        let tokens = tokens(&faded);

        assert_eq!(tokens.menu.mode, Mode::Dark);
        assert!(tokens.menu.translucent);
        assert!((tokens.menu.palette.popover.a - 0.5).abs() < 1e-6);
        assert!((tokens.palette.background.a - 0.5).abs() < 1e-6);
    }

    #[test]
    fn color_settings_apply_to_the_palette_of_from_tokens() {
        let mut original = light().tokens();
        original.palette.background = Color::BLACK;

        let tokens = Config::from_tokens("color settings", original)
            .accent(Accent::Blue)
            .tokens();

        assert_eq!(tokens.palette.background, Color::BLACK);
        assert_eq!(
            tokens.palette.primary,
            light().accent(Accent::Blue).tokens().palette.primary
        );
    }

    #[test]
    fn faded_themes_fade_every_color() {
        let theme = light().name("faded themes fade every color").build();
        let faded = faded(&theme, 0.5).expect("a faded theme");
        let palette = faded.extended_palette();

        assert!((palette.success.base.color.a - 0.5).abs() < 1e-6);
        assert!((palette.warning.base.color.a - 0.5).abs() < 1e-6);
        assert_eq!(theme.extended_palette().success.base.color.a, 1.0);
    }

    #[test]
    fn a_nan_opacity_does_not_fade() {
        assert!(faded(&light().build(), f32::NAN).is_none());
        assert!(faded(&light().build(), 1.0).is_none());
        assert!(faded(&light().build(), 0.0).is_some());
    }

    #[test]
    fn menus_have_the_palette_of_the_menus() {
        let tokens = light().menu_color(MenuColor::Inverted).tokens();
        let menu = tokens.menu();

        assert_eq!(menu.palette, tokens.menu.palette);
        assert_ne!(menu.palette, tokens.palette);
        assert_eq!(menu.radius, tokens.radius);
    }

    /// The cache of the faded themes keeps 513 of them at most.
    #[test]
    fn the_cache_of_faded_themes_is_bounded() {
        // A thread of its own: the cache is per thread.
        std::thread::spawn(|| {
            let cached =
                || FADED.with_borrow(|cache| cache.values().map(HashMap::len).sum::<usize>());
            let themes: Vec<Theme> = (0..22)
                .map(|index| light().name(format!("cache {index}")).build())
                .collect();
            let mut levels = themes
                .iter()
                .flat_map(|theme| (0..24).map(move |step| (theme, step as f32 / 24.0)));

            for (theme, opacity) in levels.by_ref().take(513) {
                let _ = faded(theme, opacity);
            }
            assert_eq!(cached(), 513);

            // Cached again, not added.
            let _ = faded(&themes[0], 0.0);
            assert_eq!(cached(), 513);

            let (theme, opacity) = levels.next().unwrap();
            let _ = faded(theme, opacity);
            assert_eq!(cached(), 1);
        })
        .join()
        .unwrap();
    }
}
