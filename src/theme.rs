//! The theme: colours, radii, spacing and fonts every control reads, and the colours by id.

use crate::Color;

#[cxx::bridge(namespace = "cutefish_rs_theme")]
mod ffi {
    struct ThemeData {
        dark_mode: bool,
        background: u32,
        second_background: u32,
        alternate_background: u32,
        text: u32,
        disabled_text: u32,
        highlight: u32,
        highlighted_text: u32,
        small_radius: f64,
        medium_radius: f64,
        big_radius: f64,
        huge_radius: f64,
        window_radius: f64,
        small_spacing: f64,
        medium_spacing: f64,
        large_spacing: f64,
        font_family: String,
        fixed_font_family: String,
        font_point_size: f64,
        icon_theme: String,
        continuous_corners: bool,
        colored_window_controls: bool,
    }

    extern "Rust" {
        type UnitCb;
        fn call_unit(cb: &mut UnitCb);
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/theme_shim.h");

        fn theme_current() -> ThemeData;
        fn theme_light() -> ThemeData;
        fn theme_dark() -> ThemeData;
        fn theme_set_current(theme: &ThemeData);
        fn theme_generation() -> u64;
        fn theme_on_changed(callback: Box<UnitCb>);
        fn theme_color(id: u16, mode: i32) -> u32;
    }
}

pub(crate) struct UnitCb(Box<dyn FnMut()>);

fn call_unit(cb: &mut UnitCb) {
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (cb.0)())).is_err() {
        eprintln!("cutefish-toolkit: a callback panicked; aborting");
        std::process::abort();
    }
}

macro_rules! int_enum_u16 {
    ($(#[$m:meta])* $name:ident { $($v:ident = $n:expr),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u16)]
        pub enum $name { $($v = $n),* }
    };
}

int_enum_u16!(
    /// The colours the toolkit's controls take from the theme.
    ColorId {
        Background = 0,
        SecondBackground = 1,
        AlternateBackground = 2,
        Text = 3,
        DisabledText = 4,
        Highlight = 5,
        HighlightedText = 6,
        DestructiveAction = 7,
        Separator = 8,
        HeaderSeparator = 9,
        ItemPressed = 10,
        TranslucentWindowBackground = 11,
        TranslucentWindowBackgroundInactive = 12,
        ButtonBackground = 13,
        ButtonBackgroundHovered = 14,
        ButtonBackgroundPressed = 15,
        ButtonFocusRing = 16,
        ComboBoxBackground = 17,
        ComboBoxBackgroundPressed = 18,
        ComboBoxFocusBorder = 19,
        RowComboBoxHovered = 20,
        RowComboBoxOpen = 21,
        ToggleBackground = 22,
        ToggleBackgroundChecked = 23,
        ToggleBorder = 24,
        ToggleBorderChecked = 25,
        ToggleFocusRing = 26,
        CheckBoxInnerEdge = 27,
        CheckBoxInnerEdgeChecked = 28,
        ToggleMark = 29,
        SwitchTrack = 30,
        SwitchTrackOn = 31,
        SwitchHandle = 32,
        SliderTrack = 33,
        SliderTrackFilled = 34,
        SliderTickMark = 35,
        SliderHandle = 36,
        SliderHandlePressed = 37,
        SliderHandleBorder = 38,
        SliderHandleShadow = 39,
        SliderHandleShadowPressed = 40,
        SegmentedControlTrack = 41,
        SegmentedControlPlate = 42,
        SegmentedControlPlateShadow = 43,
        SegmentedControlTextPressed = 44,
        SegmentedTabBackground = 45,
        SegmentedTabPlateShadow = 46,
        ScrollBarThumb = 47,
        ScrollBarThumbDragging = 48,
        TextFieldPlaceholder = 49,
        TextFieldFocusRing = 50,
        RoundButtonHovered = 51,
        RoundButtonPressed = 52,
        HeaderButtonTint = 53,
        AlertBackground = 54,
        AlertText = 55,
        DialogButtonBackground = 56,
        DialogButtonBackgroundPressed = 57,
        DialogButtonProminentText = 58,
        DialogButtonDestructiveBackground = 59,
        DialogButtonDestructiveText = 60,
        DialogButtonFocusRing = 61,
        MenuHighlight = 62,
        MenuSeparator = 63,
        MenuDisabledText = 64,
        MenuShortcutText = 65,
        MenuArrow = 66,
        MenuArrowDisabled = 67,
        MenuScrollIndicator = 68,
        WindowTabBarTrack = 69,
        WindowTabBarSelected = 70,
        WindowTabBarSelectedEdge = 71,
        ToolTipBackground = 72,
        ToolTipShadow = 73,
        ToastShadow = 74,
    }
);

impl ColorId {
    /// The colour in the current theme.
    pub fn color(self) -> Color {
        Color::from_argb(ffi::theme_color(self as u16, -1))
    }
    /// The colour in the light (`false`) or dark (`true`) theme.
    pub fn color_for(self, dark: bool) -> Color {
        Color::from_argb(ffi::theme_color(self as u16, dark as i32))
    }
}

/// The look every control follows.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub dark_mode: bool,
    pub background: Color,
    pub second_background: Color,
    pub alternate_background: Color,
    pub text: Color,
    pub disabled_text: Color,
    pub highlight: Color,
    pub highlighted_text: Color,
    pub small_radius: f64,
    pub medium_radius: f64,
    pub big_radius: f64,
    pub huge_radius: f64,
    pub window_radius: f64,
    pub small_spacing: f64,
    pub medium_spacing: f64,
    pub large_spacing: f64,
    pub font_family: String,
    pub fixed_font_family: String,
    /// In points; see [`font_size`](Self::font_size).
    pub font_point_size: f64,
    pub icon_theme: String,
    pub continuous_corners: bool,
    pub colored_window_controls: bool,
}

impl Theme {
    fn from_data(d: ffi::ThemeData) -> Theme {
        Theme {
            dark_mode: d.dark_mode,
            background: Color::from_argb(d.background),
            second_background: Color::from_argb(d.second_background),
            alternate_background: Color::from_argb(d.alternate_background),
            text: Color::from_argb(d.text),
            disabled_text: Color::from_argb(d.disabled_text),
            highlight: Color::from_argb(d.highlight),
            highlighted_text: Color::from_argb(d.highlighted_text),
            small_radius: d.small_radius,
            medium_radius: d.medium_radius,
            big_radius: d.big_radius,
            huge_radius: d.huge_radius,
            window_radius: d.window_radius,
            small_spacing: d.small_spacing,
            medium_spacing: d.medium_spacing,
            large_spacing: d.large_spacing,
            font_family: d.font_family,
            fixed_font_family: d.fixed_font_family,
            font_point_size: d.font_point_size,
            icon_theme: d.icon_theme,
            continuous_corners: d.continuous_corners,
            colored_window_controls: d.colored_window_controls,
        }
    }

    fn to_data(&self) -> ffi::ThemeData {
        ffi::ThemeData {
            dark_mode: self.dark_mode,
            background: self.background.argb(),
            second_background: self.second_background.argb(),
            alternate_background: self.alternate_background.argb(),
            text: self.text.argb(),
            disabled_text: self.disabled_text.argb(),
            highlight: self.highlight.argb(),
            highlighted_text: self.highlighted_text.argb(),
            small_radius: self.small_radius,
            medium_radius: self.medium_radius,
            big_radius: self.big_radius,
            huge_radius: self.huge_radius,
            window_radius: self.window_radius,
            small_spacing: self.small_spacing,
            medium_spacing: self.medium_spacing,
            large_spacing: self.large_spacing,
            font_family: self.font_family.clone(),
            fixed_font_family: self.fixed_font_family.clone(),
            font_point_size: self.font_point_size,
            icon_theme: self.icon_theme.clone(),
            continuous_corners: self.continuous_corners,
            colored_window_controls: self.colored_window_controls,
        }
    }

    /// The theme in use (the session's appearance, unless [`set_current`](Self::set_current) overrode it).
    pub fn current() -> Theme {
        Theme::from_data(ffi::theme_current())
    }
    pub fn light() -> Theme {
        Theme::from_data(ffi::theme_light())
    }
    pub fn dark() -> Theme {
        Theme::from_data(ffi::theme_dark())
    }
    /// Replaces the theme; every window repaints.
    pub fn set_current(theme: &Theme) {
        ffi::theme_set_current(&theme.to_data());
    }
    /// Changes each time the theme does; use it to know when cached colours are stale.
    pub fn generation() -> u64 {
        ffi::theme_generation()
    }
    /// Called when the theme changes. Replaces the previous handler.
    pub fn on_changed(f: impl FnMut() + 'static) {
        ffi::theme_on_changed(Box::new(UnitCb(Box::new(f))));
    }
    /// The font size in logical pixels.
    pub fn font_size(&self) -> f64 {
        self.font_point_size * 4.0 / 3.0
    }
    pub fn small_font_size(&self) -> f64 {
        (self.font_point_size - 2.0) * 4.0 / 3.0
    }
}

/// The toolkit's accent colours.
pub mod accent {
    use crate::Color;
    pub const BLUE: Color = Color(0xFF1A76FF);
    pub const RED: Color = Color(0xFFFF5C6D);
    pub const GREEN: Color = Color(0xFF35BF56);
    pub const PURPLE: Color = Color(0xFF8266FF);
    pub const PINK: Color = Color(0xFFCA64AC);
    pub const ORANGE: Color = Color(0xFFFEA042);
    pub const GREY: Color = Color(0xFF4F596B);
}

