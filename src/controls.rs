//! Controls: labels, text input, toggles, sliders, combo boxes, segmented controls, scroll bars
//! and header buttons.
//!
//! Every view here is created from a container ([`Handle<Column>`](crate::Column) and friends)
//! and comes back as a typed [`Handle`]. A `Handle<SearchField>` has every `Handle<TextField>`
//! method, a `Handle<StyledLabel>` every label method, and the toggles share theirs.

use std::pin::Pin;

use cxx::UniquePtr;

use crate::{Color, Container, Handle, Margins, Point, Rect};

#[cxx::bridge(namespace = "cutefish_rs_controls")]
mod ffi {
    /// One run of a rich-text label.
    struct SpanData {
        text: String,
        weight: i32,
        has_color: bool,
        color: u32,
        italic: bool,
        underline: bool,
        link: String,
    }

    extern "Rust" {
        type UnitCb;
        type BoolCb;
        type IntCb;
        type F64Cb;
        type StrPred;
        type ValueText;
        fn call_unit(cb: &mut UnitCb);
        fn call_bool(cb: &mut BoolCb, value: bool);
        fn call_int(cb: &mut IntCb, value: i32);
        fn call_f64(cb: &mut F64Cb, value: f64);
        fn call_str_pred(cb: &mut StrPred, text: &str) -> bool;
        fn call_value_text(cb: &mut ValueText, value: f64) -> String;
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/controls_shim.h");

        #[namespace = "cutefish::ui"]
        type View = crate::ffi::View;
        #[namespace = "cutefish::ui"]
        type ButtonGroup;

        fn make(kind: i32, text: &str) -> UniquePtr<View>;
        fn make_scroll_bar(orientation: i32) -> UniquePtr<View>;
        fn make_round_image_button(icon: &str, size: f64) -> UniquePtr<View>;
        fn make_header_button(artwork: &str, size: f64) -> UniquePtr<View>;
        fn make_segmented(items: Vec<String>, style: i32) -> UniquePtr<View>;
        fn label_set_font_features(view: Pin<&mut View>, names: Vec<String>, values: Vec<i32>);
        fn label_set_font_family(view: Pin<&mut View>, family: &str);
        fn label_set_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn label_set_fades_when_disabled(view: Pin<&mut View>, a1: bool);
        fn label_set_subpixel(view: Pin<&mut View>, a1: bool);
        fn label_set_letter_spacing(view: Pin<&mut View>, a1: f64);
        fn label_set_wrap(view: Pin<&mut View>, a1: bool);
        fn label_set_wrap_anywhere(view: Pin<&mut View>, a1: bool);
        fn label_set_fixed_line_height(view: Pin<&mut View>, a1: f64);
        fn label_set_elide(view: Pin<&mut View>, a1: i32);
        fn label_set_max_lines(view: Pin<&mut View>, a1: i32);
        fn label_set_alignment(view: Pin<&mut View>, a1: i32);
        fn label_set_vertically_centered(view: Pin<&mut View>, a1: bool);
        fn label_set_spans(view: Pin<&mut View>, spans: Vec<SpanData>);
        fn label_text(view: &View) -> String;
        fn label_line_count(view: &View) -> usize;
        fn label_line_geometry(view: &View, line: usize) -> Vec<f64>;
        fn label_link_at(view: &View, x: f64, y: f64) -> String;
        fn label_is_elided(view: &View) -> bool;
        fn label_shown_text(view: &View) -> String;
        fn label_baseline_offset(view: &View) -> f64;
        fn styled_label_set_style(view: Pin<&mut View>, style: i32, argb: u32);
        fn styled_label_style(view: &View) -> i32;
        fn field_text(view: &View) -> String;
        fn field_set_text(view: Pin<&mut View>, a1: &str);
        fn field_set_placeholder(view: Pin<&mut View>, a1: &str);
        fn field_set_echo_mode(view: Pin<&mut View>, a1: i32);
        fn field_echo_mode(view: &View) -> i32;
        fn field_set_read_only(view: Pin<&mut View>, a1: bool);
        fn field_is_read_only(view: &View) -> bool;
        fn field_set_input_purpose(view: Pin<&mut View>, a1: i32);
        fn field_set_input_hints(view: Pin<&mut View>, a1: u32);
        fn field_set_max_length(view: Pin<&mut View>, a1: usize);
        fn field_set_validator(view: Pin<&mut View>, a1: Box<StrPred>);
        fn field_set_font_size(view: Pin<&mut View>, a1: f64);
        fn field_set_font_weight(view: Pin<&mut View>, a1: i32);
        fn field_set_font_family(view: Pin<&mut View>, a1: &str);
        fn field_set_centered(view: Pin<&mut View>, a1: bool);
        fn field_set_right_aligned(view: Pin<&mut View>, a1: bool);
        fn field_set_text_margins(view: Pin<&mut View>, a1: f64, a2: f64);
        fn field_set_frame_visible(view: Pin<&mut View>, a1: bool);
        fn field_set_fades_when_disabled(view: Pin<&mut View>, a1: bool);
        fn field_set_text_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn field_set_placeholder_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn field_set_selection_colors(view: Pin<&mut View>, has_bg: bool, bg: u32, has_text: bool, text: u32);
        fn field_set_password_character(view: Pin<&mut View>, a1: &str);
        fn field_set_caret_width(view: Pin<&mut View>, a1: f64);
        fn field_set_cursor_flash_time(view: Pin<&mut View>, a1: i32);
        fn field_set_select_by_mouse(view: Pin<&mut View>, a1: bool);
        fn field_set_clipboard_enabled(view: Pin<&mut View>, a1: bool);
        fn field_set_context_menu_enabled(view: Pin<&mut View>, a1: bool);
        fn field_clear(view: Pin<&mut View>);
        fn field_cursor(view: &View) -> usize;
        fn field_set_cursor(view: Pin<&mut View>, a1: usize);
        fn field_select(view: Pin<&mut View>, anchor: usize, cursor: usize);
        fn field_select_all(view: Pin<&mut View>);
        fn field_has_selection(view: &View) -> bool;
        fn field_selected_text(view: &View) -> String;
        fn field_preedit(view: &View) -> String;
        fn field_edit_action(view: Pin<&mut View>, action: i32);
        fn field_baseline(view: &View) -> f64;
        fn field_on_text_changed(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn field_on_text_edited(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn field_on_accepted(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn field_on_editing_finished(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn search_set_fill(view: Pin<&mut View>, has: bool, argb: u32);
        fn search_set_icon_metrics(view: Pin<&mut View>, inset: f64, gap: f64, hit_margin: f64);
        fn search_set_glyph_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn area_text(view: &View) -> String;
        fn area_set_text(view: Pin<&mut View>, a1: &str);
        fn area_set_placeholder(view: Pin<&mut View>, a1: &str);
        fn area_set_read_only(view: Pin<&mut View>, a1: bool);
        fn area_is_read_only(view: &View) -> bool;
        fn area_set_wrap_mode(view: Pin<&mut View>, a1: i32);
        fn area_set_padding(view: Pin<&mut View>, a1: f64, a2: f64, a3: f64, a4: f64);
        fn area_set_frame_visible(view: Pin<&mut View>, a1: bool);
        fn area_set_font_size(view: Pin<&mut View>, a1: f64);
        fn area_set_font(view: Pin<&mut View>, family: &str, size: f64, weight: i32);
        fn area_set_alignment(view: Pin<&mut View>, a1: i32);
        fn area_set_vertically_centered(view: Pin<&mut View>, a1: bool);
        fn area_set_text_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn area_set_selection_colors(view: Pin<&mut View>, has_bg: bool, bg: u32, has_text: bool, text: u32);
        fn area_set_persistent_selection(view: Pin<&mut View>, a1: bool);
        fn area_cursor(view: &View) -> usize;
        fn area_set_cursor(view: Pin<&mut View>, a1: usize);
        fn area_select(view: Pin<&mut View>, anchor: usize, cursor: usize);
        fn area_select_all(view: Pin<&mut View>);
        fn area_has_selection(view: &View) -> bool;
        fn area_selected_text(view: &View) -> String;
        fn area_preedit(view: &View) -> String;
        fn area_edit_action(view: Pin<&mut View>, action: i32);
        fn area_height_for_width(view: &View, width: f64) -> f64;
        fn area_on_text_changed(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn toggle_set_text(view: Pin<&mut View>, a1: &str);
        fn toggle_text(view: &View) -> String;
        fn toggle_set_padding(view: Pin<&mut View>, a1: f64, a2: f64, a3: f64, a4: f64);
        fn toggle_is_checked(view: &View) -> bool;
        fn toggle_set_checked(view: Pin<&mut View>, a1: bool);
        fn toggle_on_toggled(view: Pin<&mut View>, a1: Box<BoolCb>);
        fn group_new() -> UniquePtr<ButtonGroup>;
        fn group_add(view: Pin<&mut ButtonGroup>, a1: Pin<&mut View>);
        fn group_remove(view: Pin<&mut ButtonGroup>, a1: Pin<&mut View>);
        fn group_checked_index(view: &ButtonGroup) -> i32;
        fn group_on_changed(view: Pin<&mut ButtonGroup>, a1: Box<IntCb>);
        fn slider_set_range(view: Pin<&mut View>, a1: f64, a2: f64);
        fn slider_set_step(view: Pin<&mut View>, a1: f64);
        fn slider_set_stepped(view: Pin<&mut View>, a1: bool);
        fn slider_set_snap_mode(view: Pin<&mut View>, a1: i32);
        fn slider_value(view: &View) -> f64;
        fn slider_set_value(view: Pin<&mut View>, a1: f64);
        fn slider_set_value_tool_tip(view: Pin<&mut View>, a1: Box<ValueText>);
        fn slider_is_pressed(view: &View) -> bool;
        fn slider_on_moved(view: Pin<&mut View>, a1: Box<F64Cb>);
        fn slider_on_pressed_changed(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn seg_set_items(view: Pin<&mut View>, a1: Vec<String>);
        fn seg_count(view: &View) -> usize;
        fn seg_current(view: &View) -> i32;
        fn seg_set_current(view: Pin<&mut View>, a1: i32, animated: bool);
        fn seg_is_gliding(view: &View) -> bool;
        fn seg_plate_rect(view: &View) -> Vec<f64>;
        fn seg_set_content_height(view: Pin<&mut View>, a1: f64);
        fn seg_set_plate_inset(view: Pin<&mut View>, a1: f64);
        fn seg_set_font_size(view: Pin<&mut View>, a1: f64);
        fn seg_set_track_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn seg_padding(view: &View) -> f64;
        fn seg_implicit_item_width(view: &View, a1: usize) -> f64;
        fn seg_on_current_changed(view: Pin<&mut View>, a1: Box<IntCb>);
        fn combo_set_items(view: Pin<&mut View>, a1: Vec<String>);
        fn combo_items(view: &View) -> Vec<String>;
        fn combo_current(view: &View) -> i32;
        fn combo_set_current(view: Pin<&mut View>, a1: i32);
        fn combo_current_text(view: &View) -> String;
        fn combo_set_item_icons(view: Pin<&mut View>, a1: Vec<String>);
        fn combo_set_font_preview(view: Pin<&mut View>, a1: bool);
        fn combo_is_menu_open(view: &View) -> bool;
        fn combo_set_editable(view: Pin<&mut View>, a1: bool);
        fn combo_is_editable(view: &View) -> bool;
        fn combo_edit_text(view: &View) -> String;
        fn combo_set_edit_text(view: Pin<&mut View>, a1: &str);
        unsafe fn combo_field(view: Pin<&mut View>) -> *mut View;
        fn combo_on_activated(view: Pin<&mut View>, a1: Box<IntCb>);
        fn combo_on_accepted(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn combo_on_edit_text_changed(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn combo_on_focus_lost(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn row_combo_set_items(view: Pin<&mut View>, texts: Vec<String>, icons: Vec<String>);
        fn row_combo_count(view: &View) -> i32;
        fn row_combo_current(view: &View) -> i32;
        fn row_combo_set_current(view: Pin<&mut View>, a1: i32);
        fn row_combo_current_text(view: &View) -> String;
        fn row_combo_set_display_text(view: Pin<&mut View>, has: bool, text: &str);
        fn row_combo_set_font_preview(view: Pin<&mut View>, a1: bool);
        fn row_combo_trailing_overhang(view: &View) -> f64;
        fn row_combo_on_activated(view: Pin<&mut View>, a1: Box<IntCb>);
        fn scrollbar_set_range(view: Pin<&mut View>, viewport: f64, content: f64, position: f64);
        fn scrollbar_set_moving(view: Pin<&mut View>, a1: bool);
        fn scrollbar_set_always_shown(view: Pin<&mut View>, a1: bool);
        fn scrollbar_set_padding(view: Pin<&mut View>, start: f64, end: f64);
        fn scrollbar_is_needed(view: &View) -> bool;
        fn scrollbar_set_dark_mode(view: Pin<&mut View>, mode: i32);
        fn scrollbar_on_position_requested(view: Pin<&mut View>, a1: Box<F64Cb>);
        fn rib_set_button_size(view: Pin<&mut View>, a1: f64);
        fn rib_button_size(view: &View) -> f64;
        fn rib_set_icon_margins(view: Pin<&mut View>, a1: f64);
        fn rib_set_icon_size(view: Pin<&mut View>, a1: f64);
        fn rib_icon_size(view: &View) -> f64;
        fn rib_set_icon_offset(view: Pin<&mut View>, a1: f64, a2: f64);
        fn rib_set_icon_name(view: Pin<&mut View>, a1: &str);
        fn rib_icon_name(view: &View) -> String;
        fn rib_set_source(view: Pin<&mut View>, a1: &str);
        fn rib_source(view: &View) -> String;
        fn rib_set_icon_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn rib_set_background_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn rib_set_hovered_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn rib_set_pressed_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn rib_set_highlighted(view: Pin<&mut View>, a1: bool);
        fn rib_is_highlighted(view: &View) -> bool;
        fn rib_set_checked(view: Pin<&mut View>, a1: bool);
        fn rib_is_checked(view: &View) -> bool;
        fn rib_set_icon_opacity(view: Pin<&mut View>, has: bool, opacity: f64);
        fn rib_is_pressed(view: &View) -> bool;
        fn rib_on_clicked(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn hb_set_artwork(view: Pin<&mut View>, a1: &str);
        fn hb_artwork(view: &View) -> String;
        fn hb_set_glyph(view: Pin<&mut View>, name: &str, size: f64);
        fn hb_set_checked(view: Pin<&mut View>, a1: bool);
        fn hb_is_checked(view: &View) -> bool;
        fn hb_set_highlighted(view: Pin<&mut View>, a1: bool);
        fn hb_set_plate_alphas(view: Pin<&mut View>, light_hover: f64, light_press: f64, dark_hover: f64, dark_press: f64);
        fn hb_set_glyph_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn hb_set_window_control(view: Pin<&mut View>, a1: bool);
        fn hb_set_group_hovered(view: Pin<&mut View>, a1: bool);
        fn hb_set_segment(view: Pin<&mut View>, a1: bool);
        fn hb_on_clicked(view: Pin<&mut View>, a1: Box<UnitCb>);
        unsafe fn hbg_add_button(view: Pin<&mut View>, glyph: &str, glyph_size: f64) -> *mut View;
        fn hbg_count(view: &View) -> usize;
        unsafe fn hbg_button(view: Pin<&mut View>, index: usize) -> *mut View;
        unsafe fn nav_back(view: Pin<&mut View>) -> *mut View;
        unsafe fn nav_forward(view: Pin<&mut View>) -> *mut View;    }
}

// ---------------------------------------------------------------------------------------------
// Callbacks the toolkit calls. A panic must not unwind into C++, so it aborts.
// ---------------------------------------------------------------------------------------------

pub struct UnitCb(Box<dyn FnMut()>);
pub struct BoolCb(Box<dyn FnMut(bool)>);
pub struct IntCb(Box<dyn FnMut(i32)>);
pub struct F64Cb(Box<dyn FnMut(f64)>);
pub struct StrPred(Box<dyn FnMut(&str) -> bool>);
pub struct ValueText(Box<dyn FnMut(f64) -> String>);

fn guard<R>(f: impl FnOnce() -> R) -> R {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => {
            eprintln!("cutefish-toolkit: a callback panicked; aborting");
            std::process::abort();
        }
    }
}

fn call_unit(cb: &mut UnitCb) {
    guard(|| (cb.0)())
}
fn call_bool(cb: &mut BoolCb, v: bool) {
    guard(|| (cb.0)(v))
}
fn call_int(cb: &mut IntCb, v: i32) {
    guard(|| (cb.0)(v))
}
fn call_f64(cb: &mut F64Cb, v: f64) {
    guard(|| (cb.0)(v))
}
fn call_str_pred(cb: &mut StrPred, text: &str) -> bool {
    guard(|| (cb.0)(text))
}
fn call_value_text(cb: &mut ValueText, v: f64) -> String {
    guard(|| (cb.0)(v))
}

fn unit(f: impl FnMut() + 'static) -> Box<UnitCb> {
    Box::new(UnitCb(Box::new(f)))
}
fn boolean(f: impl FnMut(bool) + 'static) -> Box<BoolCb> {
    Box::new(BoolCb(Box::new(f)))
}
fn int(f: impl FnMut(i32) + 'static) -> Box<IntCb> {
    Box::new(IntCb(Box::new(f)))
}
fn number(f: impl FnMut(f64) + 'static) -> Box<F64Cb> {
    Box::new(F64Cb(Box::new(f)))
}

fn opt(c: Option<Color>) -> (bool, u32) {
    (c.is_some(), c.map_or(0, Color::argb))
}

// ---------------------------------------------------------------------------------------------
// Marker types and the traits that group them
// ---------------------------------------------------------------------------------------------

macro_rules! kinds {
    ($($(#[$m:meta])* $name:ident),* $(,)?) => { $($(#[$m])* pub struct $name;)* };
}
kinds! {
    /// A label with its own colour for a symbolic style: raised or sunken text.
    StyledLabel,
    /// A one-line text editor.
    TextField,
    /// A text field with a search icon and a clear button.
    SearchField,
    /// A multi-line text editor.
    TextArea,
    CheckBox,
    RadioButton,
    Switch,
    Slider,
    SegmentedControl,
    /// A drop-down list, optionally editable.
    ComboBox,
    /// A combo box whose rows show an icon and text.
    RowComboBox,
    ScrollBar,
    RoundImageButton,
    HeaderButton,
    HeaderButtonGroup,
    NavigationButtons,
}

// ---------------------------------------------------------------------------------------------
// Enums
// ---------------------------------------------------------------------------------------------

macro_rules! int_enum {
    ($(#[$m:meta])* $name:ident { $($(#[$vm:meta])* $v:ident = $n:expr),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($(#[$vm])* $v = $n),* }
        impl $name {
            #[allow(dead_code)]
            fn from_i32(v: i32) -> Self {
                match v { $($n => $name::$v,)* _ => [$($name::$v),*][0] }
            }
        }
    };
}

int_enum!(TextAlignment { Left = 0, Center = 1, Right = 2 });
int_enum!(
    /// Where an overlong label is cut.
    Elide { None = 0, Right = 1, Middle = 2 }
);
int_enum!(EchoMode { Normal = 0, Password = 1 });
int_enum!(TextPurpose { Normal = 0, Password = 1, Number = 2, Email = 3, Url = 4, Digits = 5 });
int_enum!(WrapMode { NoWrap = 0, WordWrap = 1, WrapAnywhere = 2, Wrap = 3 });
int_enum!(SnapMode { NoSnap = 0, SnapAlways = 1, SnapOnRelease = 2 });
int_enum!(SegmentedStyle { Segmented = 0, Tabs = 1 });
int_enum!(Orientation { Horizontal = 0, Vertical = 1 });
int_enum!(LabelStyle { Normal = 0, Raised = 1, Sunken = 2 });

/// text-input-v3 content hints, as a bit mask for [`Handle::set_input_hints`].
pub mod text_hints {
    pub const COMPLETION: u32 = 0x1;
    pub const SPELLCHECK: u32 = 0x2;
    pub const AUTO_CAPITALIZATION: u32 = 0x4;
    pub const LOWERCASE: u32 = 0x8;
    pub const UPPERCASE: u32 = 0x10;
    pub const TITLECASE: u32 = 0x20;
    pub const HIDDEN_TEXT: u32 = 0x40;
    pub const SENSITIVE_DATA: u32 = 0x80;
    pub const LATIN: u32 = 0x100;
    pub const MULTILINE: u32 = 0x200;
}

/// One run of text in [`Handle::set_spans`].
#[derive(Clone, Debug, Default)]
pub struct Span {
    pub text: String,
    /// 0 keeps the label's weight.
    pub weight: i32,
    pub color: Option<Color>,
    pub italic: bool,
    pub underline: bool,
    /// Non-empty makes the run a link, reported by [`Handle::link_at`].
    pub link: String,
}

/// Line metrics of a laid-out label, logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineGeometry {
    pub width: f64,
    pub top: f64,
    pub baseline: f64,
    pub height: f64,
}

// ---------------------------------------------------------------------------------------------
// Constructors on containers
// ---------------------------------------------------------------------------------------------

impl<K: Container> Handle<K> {
    pub fn styled_label(&self, text: &str) -> Handle<StyledLabel> {
        self.child(ffi::make(11, text))
    }
    pub fn text_field(&self) -> Handle<TextField> {
        self.child(ffi::make(0, ""))
    }
    pub fn text_area(&self) -> Handle<TextArea> {
        self.child(ffi::make(1, ""))
    }
    /// `placeholder` is shown while the field is empty.
    pub fn search_field(&self, placeholder: &str) -> Handle<SearchField> {
        self.child(ffi::make(2, placeholder))
    }
    pub fn check_box(&self, text: &str) -> Handle<CheckBox> {
        self.child(ffi::make(3, text))
    }
    pub fn radio_button(&self, text: &str) -> Handle<RadioButton> {
        self.child(ffi::make(4, text))
    }
    pub fn switch(&self, text: &str) -> Handle<Switch> {
        self.child(ffi::make(5, text))
    }
    pub fn slider(&self) -> Handle<Slider> {
        self.child(ffi::make(6, ""))
    }
    pub fn combo_box(&self, items: &[&str]) -> Handle<ComboBox> {
        let handle = self.child::<ComboBox>(ffi::make(7, ""));
        handle.set_items(items);
        handle
    }
    pub fn row_combo_box(&self, items: &[&str]) -> Handle<RowComboBox> {
        let handle = self.child::<RowComboBox>(ffi::make(8, ""));
        handle.set_items(items);
        handle
    }
    pub fn segmented_control(&self, items: &[&str], style: SegmentedStyle) -> Handle<SegmentedControl> {
        self.child(ffi::make_segmented(items.iter().map(|s| s.to_string()).collect(), style as i32))
    }
    pub fn scroll_bar(&self, orientation: Orientation) -> Handle<ScrollBar> {
        self.child(ffi::make_scroll_bar(orientation as i32))
    }
    /// A round button showing the theme icon `icon`, `size` logical pixels across.
    pub fn round_image_button(&self, icon: &str, size: f64) -> Handle<RoundImageButton> {
        self.child(ffi::make_round_image_button(icon, size))
    }
    pub fn header_button(&self, artwork: &str, size: f64) -> Handle<HeaderButton> {
        self.child(ffi::make_header_button(artwork, size))
    }
    pub fn header_button_group(&self) -> Handle<HeaderButtonGroup> {
        self.child(ffi::make(9, ""))
    }
    /// A back and a forward button, as in a file manager's header.
    pub fn navigation_buttons(&self) -> Handle<NavigationButtons> {
        self.child(ffi::make(10, ""))
    }
}

// ---------------------------------------------------------------------------------------------
// Label
// ---------------------------------------------------------------------------------------------

impl_handle! { [crate::Label, StyledLabel] {
    pub fn text(&self) -> String {
        self.with(|v| ffi::label_text(&*v)).unwrap_or_default()
    }
    /// OpenType feature tags and values, e.g. `[("tnum", 1)]`.
    pub fn set_font_features(&self, features: &[(&str, i32)]) {
        let names = features.iter().map(|f| f.0.to_string()).collect();
        let values = features.iter().map(|f| f.1).collect();
        self.with(|v| ffi::label_set_font_features(v, names, values));
    }
    pub fn set_font_family(&self, family: &str) {
        self.with(|v| ffi::label_set_font_family(v, family));
    }
    /// `None` is the theme's text colour.
    pub fn set_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::label_set_color(v, has, argb));
    }
    pub fn set_fades_when_disabled(&self, fades: bool) {
        self.with(|v| ffi::label_set_fades_when_disabled(v, fades));
    }
    pub fn set_subpixel_antialiasing(&self, subpixel: bool) {
        self.with(|v| ffi::label_set_subpixel(v, subpixel));
    }
    pub fn set_letter_spacing(&self, spacing: f64) {
        self.with(|v| ffi::label_set_letter_spacing(v, spacing));
    }
    pub fn set_wrap(&self, wrap: bool) {
        self.with(|v| ffi::label_set_wrap(v, wrap));
    }
    pub fn set_wrap_anywhere(&self, anywhere: bool) {
        self.with(|v| ffi::label_set_wrap_anywhere(v, anywhere));
    }
    pub fn set_fixed_line_height(&self, height: f64) {
        self.with(|v| ffi::label_set_fixed_line_height(v, height));
    }
    pub fn set_elide(&self, elide: Elide) {
        self.with(|v| ffi::label_set_elide(v, elide as i32));
    }
    pub fn set_maximum_line_count(&self, count: i32) {
        self.with(|v| ffi::label_set_max_lines(v, count));
    }
    pub fn set_text_alignment(&self, alignment: TextAlignment) {
        self.with(|v| ffi::label_set_alignment(v, alignment as i32));
    }
    pub fn set_vertically_centered(&self, centered: bool) {
        self.with(|v| ffi::label_set_vertically_centered(v, centered));
    }
    /// Rich text: runs with their own weight, colour, style and links. Replaces the text.
    pub fn set_spans(&self, spans: &[Span]) {
        let spans = spans
            .iter()
            .map(|s| {
                let (has_color, color) = opt(s.color);
                ffi::SpanData {
                    text: s.text.clone(),
                    weight: s.weight,
                    has_color,
                    color,
                    italic: s.italic,
                    underline: s.underline,
                    link: s.link.clone(),
                }
            })
            .collect();
        self.with(|v| ffi::label_set_spans(v, spans));
    }
    pub fn line_count(&self) -> usize {
        self.with(|v| ffi::label_line_count(&*v)).unwrap_or(0)
    }
    pub fn line_geometry(&self, line: usize) -> Option<LineGeometry> {
        let g = self.with(|v| ffi::label_line_geometry(&*v, line))?;
        (g.len() == 4).then(|| LineGeometry { width: g[0], top: g[1], baseline: g[2], height: g[3] })
    }
    /// The link under `point` (label coordinates), empty for none.
    pub fn link_at(&self, point: Point) -> String {
        self.with(|v| ffi::label_link_at(&*v, point.x, point.y)).unwrap_or_default()
    }
    pub fn is_elided(&self) -> bool {
        self.with(|v| ffi::label_is_elided(&*v)).unwrap_or(false)
    }
    /// The text as drawn, elision included.
    pub fn shown_text(&self) -> String {
        self.with(|v| ffi::label_shown_text(&*v)).unwrap_or_default()
    }
    pub fn baseline_offset(&self) -> f64 {
        self.with(|v| ffi::label_baseline_offset(&*v)).unwrap_or(0.0)
    }
} }

impl Handle<StyledLabel> {
    pub fn set_text(&self, text: &str) {
        self.with(|v| crate::ffi::label_set_text(v, text));
    }
    pub fn set_font_size(&self, size: f64) {
        self.with(|v| crate::ffi::label_set_font_size(v, size));
    }
    pub fn set_weight(&self, weight: i32) {
        self.with(|v| crate::ffi::label_set_weight(v, weight));
    }
    pub fn set_style(&self, style: LabelStyle, color: Color) {
        self.with(|v| ffi::styled_label_set_style(v, style as i32, color.argb()));
    }
    pub fn style(&self) -> LabelStyle {
        LabelStyle::from_i32(self.with(|v| ffi::styled_label_style(&*v)).unwrap_or(0))
    }
}

// ---------------------------------------------------------------------------------------------
// TextField / SearchField
// ---------------------------------------------------------------------------------------------

impl_handle! { [TextField, SearchField] {
    pub fn text(&self) -> String {
        self.with(|v| ffi::field_text(&*v)).unwrap_or_default()
    }
    pub fn set_text(&self, text: &str) {
        self.with(|v| ffi::field_set_text(v, text));
    }
    pub fn set_placeholder(&self, placeholder: &str) {
        self.with(|v| ffi::field_set_placeholder(v, placeholder));
    }
    pub fn set_echo_mode(&self, mode: EchoMode) {
        self.with(|v| ffi::field_set_echo_mode(v, mode as i32));
    }
    pub fn echo_mode(&self) -> EchoMode {
        EchoMode::from_i32(self.with(|v| ffi::field_echo_mode(&*v)).unwrap_or(0))
    }
    pub fn set_read_only(&self, read_only: bool) {
        self.with(|v| ffi::field_set_read_only(v, read_only));
    }
    pub fn is_read_only(&self) -> bool {
        self.with(|v| ffi::field_is_read_only(&*v)).unwrap_or(false)
    }
    /// What the field is for, so an on-screen keyboard can fit.
    pub fn set_input_purpose(&self, purpose: TextPurpose) {
        self.with(|v| ffi::field_set_input_purpose(v, purpose as i32));
    }
    /// A mask of [`text_hints`].
    pub fn set_input_hints(&self, hints: u32) {
        self.with(|v| ffi::field_set_input_hints(v, hints));
    }
    /// 0 for no limit.
    pub fn set_maximum_length(&self, length: usize) {
        self.with(|v| ffi::field_set_max_length(v, length));
    }
    /// Edits that make the validator return `false` are refused.
    pub fn set_validator(&self, validator: impl FnMut(&str) -> bool + 'static) {
        let cb = Box::new(StrPred(Box::new(validator)));
        self.with(|v| ffi::field_set_validator(v, cb));
    }
    pub fn set_font_size(&self, size: f64) {
        self.with(|v| ffi::field_set_font_size(v, size));
    }
    pub fn set_font_weight(&self, weight: i32) {
        self.with(|v| ffi::field_set_font_weight(v, weight));
    }
    pub fn set_font_family(&self, family: &str) {
        self.with(|v| ffi::field_set_font_family(v, family));
    }
    pub fn set_horizontally_centered(&self, centered: bool) {
        self.with(|v| ffi::field_set_centered(v, centered));
    }
    pub fn set_right_aligned(&self, right: bool) {
        self.with(|v| ffi::field_set_right_aligned(v, right));
    }
    pub fn set_text_margins(&self, left: f64, right: f64) {
        self.with(|v| ffi::field_set_text_margins(v, left, right));
    }
    pub fn set_frame_visible(&self, visible: bool) {
        self.with(|v| ffi::field_set_frame_visible(v, visible));
    }
    pub fn set_fades_when_disabled(&self, fades: bool) {
        self.with(|v| ffi::field_set_fades_when_disabled(v, fades));
    }
    pub fn set_text_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::field_set_text_color(v, has, argb));
    }
    pub fn set_placeholder_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::field_set_placeholder_color(v, has, argb));
    }
    pub fn set_selection_colors(&self, background: Option<Color>, text: Option<Color>) {
        let (hb, b) = opt(background);
        let (ht, t) = opt(text);
        self.with(|v| ffi::field_set_selection_colors(v, hb, b, ht, t));
    }
    /// The character drawn for each one typed in [`EchoMode::Password`].
    pub fn set_password_character(&self, character: &str) {
        self.with(|v| ffi::field_set_password_character(v, character));
    }
    pub fn set_caret_width(&self, width: f64) {
        self.with(|v| ffi::field_set_caret_width(v, width));
    }
    pub fn set_cursor_flash_time(&self, milliseconds: i32) {
        self.with(|v| ffi::field_set_cursor_flash_time(v, milliseconds));
    }
    pub fn set_select_by_mouse(&self, select: bool) {
        self.with(|v| ffi::field_set_select_by_mouse(v, select));
    }
    pub fn set_clipboard_enabled(&self, enabled: bool) {
        self.with(|v| ffi::field_set_clipboard_enabled(v, enabled));
    }
    pub fn set_context_menu_enabled(&self, enabled: bool) {
        self.with(|v| ffi::field_set_context_menu_enabled(v, enabled));
    }
    pub fn clear(&self) {
        self.with(|v| ffi::field_clear(v));
    }
    /// A byte offset into the text.
    pub fn cursor_position(&self) -> usize {
        self.with(|v| ffi::field_cursor(&*v)).unwrap_or(0)
    }
    pub fn set_cursor_position(&self, position: usize) {
        self.with(|v| ffi::field_set_cursor(v, position));
    }
    pub fn select(&self, anchor: usize, cursor: usize) {
        self.with(|v| ffi::field_select(v, anchor, cursor));
    }
    pub fn select_all(&self) {
        self.with(|v| ffi::field_select_all(v));
    }
    pub fn has_selection(&self) -> bool {
        self.with(|v| ffi::field_has_selection(&*v)).unwrap_or(false)
    }
    pub fn selected_text(&self) -> String {
        self.with(|v| ffi::field_selected_text(&*v)).unwrap_or_default()
    }
    /// The input method's uncommitted text.
    pub fn preedit(&self) -> String {
        self.with(|v| ffi::field_preedit(&*v)).unwrap_or_default()
    }
    pub fn cut(&self) {
        self.with(|v| ffi::field_edit_action(v, 0));
    }
    pub fn copy(&self) {
        self.with(|v| ffi::field_edit_action(v, 1));
    }
    pub fn paste(&self) {
        self.with(|v| ffi::field_edit_action(v, 2));
    }
    pub fn undo(&self) {
        self.with(|v| ffi::field_edit_action(v, 3));
    }
    pub fn redo(&self) {
        self.with(|v| ffi::field_edit_action(v, 4));
    }
    /// Distance from the top of the field to the text baseline.
    pub fn baseline(&self) -> f64 {
        self.with(|v| ffi::field_baseline(&*v)).unwrap_or(0.0)
    }
    /// The text changed, from code or from the user.
    pub fn on_text_changed(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::field_on_text_changed(v, unit(f)));
    }
    /// The user changed the text.
    pub fn on_text_edited(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::field_on_text_edited(v, unit(f)));
    }
    /// Return was pressed.
    pub fn on_accepted(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::field_on_accepted(v, unit(f)));
    }
    /// Return was pressed or the field lost focus.
    pub fn on_editing_finished(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::field_on_editing_finished(v, unit(f)));
    }
} }

impl Handle<SearchField> {
    /// `None` is the theme's fill.
    pub fn set_fill(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::search_set_fill(v, has, argb));
    }
    pub fn set_icon_metrics(&self, inset: f64, gap: f64, hit_margin: f64) {
        self.with(|v| ffi::search_set_icon_metrics(v, inset, gap, hit_margin));
    }
    pub fn set_glyph_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::search_set_glyph_color(v, has, argb));
    }
}

// ---------------------------------------------------------------------------------------------
// TextArea
// ---------------------------------------------------------------------------------------------

impl Handle<TextArea> {
    pub fn text(&self) -> String {
        self.with(|v| ffi::area_text(&*v)).unwrap_or_default()
    }
    pub fn set_text(&self, text: &str) {
        self.with(|v| ffi::area_set_text(v, text));
    }
    pub fn set_placeholder(&self, placeholder: &str) {
        self.with(|v| ffi::area_set_placeholder(v, placeholder));
    }
    pub fn set_read_only(&self, read_only: bool) {
        self.with(|v| ffi::area_set_read_only(v, read_only));
    }
    pub fn is_read_only(&self) -> bool {
        self.with(|v| ffi::area_is_read_only(&*v)).unwrap_or(false)
    }
    pub fn set_wrap_mode(&self, mode: WrapMode) {
        self.with(|v| ffi::area_set_wrap_mode(v, mode as i32));
    }
    pub fn set_padding(&self, padding: Margins) {
        self.with(|v| ffi::area_set_padding(v, padding.left, padding.top, padding.right, padding.bottom));
    }
    pub fn set_frame_visible(&self, visible: bool) {
        self.with(|v| ffi::area_set_frame_visible(v, visible));
    }
    pub fn set_font_size(&self, size: f64) {
        self.with(|v| ffi::area_set_font_size(v, size));
    }
    pub fn set_font(&self, family: &str, pixel_size: f64, weight: i32) {
        self.with(|v| ffi::area_set_font(v, family, pixel_size, weight));
    }
    pub fn set_horizontal_alignment(&self, alignment: TextAlignment) {
        self.with(|v| ffi::area_set_alignment(v, alignment as i32));
    }
    pub fn set_vertically_centered(&self, centered: bool) {
        self.with(|v| ffi::area_set_vertically_centered(v, centered));
    }
    pub fn set_text_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::area_set_text_color(v, has, argb));
    }
    pub fn set_selection_colors(&self, background: Option<Color>, text: Option<Color>) {
        let (hb, b) = opt(background);
        let (ht, t) = opt(text);
        self.with(|v| ffi::area_set_selection_colors(v, hb, b, ht, t));
    }
    /// Keep the selection drawn while the area is not focused.
    pub fn set_persistent_selection(&self, persistent: bool) {
        self.with(|v| ffi::area_set_persistent_selection(v, persistent));
    }
    pub fn cursor_position(&self) -> usize {
        self.with(|v| ffi::area_cursor(&*v)).unwrap_or(0)
    }
    pub fn set_cursor_position(&self, position: usize) {
        self.with(|v| ffi::area_set_cursor(v, position));
    }
    pub fn select(&self, anchor: usize, cursor: usize) {
        self.with(|v| ffi::area_select(v, anchor, cursor));
    }
    pub fn select_all(&self) {
        self.with(|v| ffi::area_select_all(v));
    }
    pub fn has_selection(&self) -> bool {
        self.with(|v| ffi::area_has_selection(&*v)).unwrap_or(false)
    }
    pub fn selected_text(&self) -> String {
        self.with(|v| ffi::area_selected_text(&*v)).unwrap_or_default()
    }
    pub fn preedit(&self) -> String {
        self.with(|v| ffi::area_preedit(&*v)).unwrap_or_default()
    }
    pub fn cut(&self) {
        self.with(|v| ffi::area_edit_action(v, 0));
    }
    pub fn copy(&self) {
        self.with(|v| ffi::area_edit_action(v, 1));
    }
    pub fn paste(&self) {
        self.with(|v| ffi::area_edit_action(v, 2));
    }
    pub fn undo(&self) {
        self.with(|v| ffi::area_edit_action(v, 3));
    }
    pub fn redo(&self) {
        self.with(|v| ffi::area_edit_action(v, 4));
    }
    pub fn height_for_width(&self, width: f64) -> f64 {
        self.with(|v| ffi::area_height_for_width(&*v, width)).unwrap_or(0.0)
    }
    pub fn on_text_changed(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::area_on_text_changed(v, unit(f)));
    }
}

// ---------------------------------------------------------------------------------------------
// Toggles
// ---------------------------------------------------------------------------------------------

impl_handle! { [CheckBox, RadioButton, Switch] {
    pub fn set_text(&self, text: &str) {
        self.with(|v| ffi::toggle_set_text(v, text));
    }
    pub fn text(&self) -> String {
        self.with(|v| ffi::toggle_text(&*v)).unwrap_or_default()
    }
    pub fn set_padding(&self, padding: Margins) {
        self.with(|v| ffi::toggle_set_padding(v, padding.left, padding.top, padding.right, padding.bottom));
    }
    pub fn is_checked(&self) -> bool {
        self.with(|v| ffi::toggle_is_checked(&*v)).unwrap_or(false)
    }
    pub fn set_checked(&self, checked: bool) {
        self.with(|v| ffi::toggle_set_checked(v, checked));
    }
    /// The user toggled it; the closure gets the new state.
    pub fn on_toggled(&self, f: impl FnMut(bool) + 'static) {
        self.with(|v| ffi::toggle_on_toggled(v, boolean(f)));
    }
} }

/// Makes radio buttons exclusive: checking one unchecks the others. Radio buttons and the group
/// may be destroyed in either order.
pub struct RadioGroup {
    group: UniquePtr<ffi::ButtonGroup>,
}

impl RadioGroup {
    pub fn new() -> Self {
        RadioGroup { group: ffi::group_new() }
    }
    fn group(&mut self) -> Pin<&mut ffi::ButtonGroup> {
        self.group.pin_mut()
    }
    pub fn add(&mut self, button: &Handle<RadioButton>) {
        button.with(|v| ffi::group_add(self.group(), v));
    }
    pub fn remove(&mut self, button: &Handle<RadioButton>) {
        button.with(|v| ffi::group_remove(self.group(), v));
    }
    /// Index of the checked button in the order they were added, -1 for none.
    pub fn checked_index(&self) -> i32 {
        ffi::group_checked_index(&self.group)
    }
    pub fn on_changed(&mut self, f: impl FnMut(i32) + 'static) {
        ffi::group_on_changed(self.group(), int(f));
    }
}

impl Default for RadioGroup {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------------------------
// Slider
// ---------------------------------------------------------------------------------------------

impl Handle<Slider> {
    pub fn set_range(&self, from: f64, to: f64) {
        self.with(|v| ffi::slider_set_range(v, from, to));
    }
    pub fn set_step_size(&self, step: f64) {
        self.with(|v| ffi::slider_set_step(v, step));
    }
    pub fn set_stepped(&self, stepped: bool) {
        self.with(|v| ffi::slider_set_stepped(v, stepped));
    }
    pub fn set_snap_mode(&self, mode: SnapMode) {
        self.with(|v| ffi::slider_set_snap_mode(v, mode as i32));
    }
    pub fn value(&self) -> f64 {
        self.with(|v| ffi::slider_value(&*v)).unwrap_or(0.0)
    }
    pub fn set_value(&self, value: f64) {
        self.with(|v| ffi::slider_set_value(v, value));
    }
    /// The text of the tool tip shown while dragging.
    pub fn set_value_tool_tip(&self, text: impl FnMut(f64) -> String + 'static) {
        let cb = Box::new(ValueText(Box::new(text)));
        self.with(|v| ffi::slider_set_value_tool_tip(v, cb));
    }
    pub fn is_pressed(&self) -> bool {
        self.with(|v| ffi::slider_is_pressed(&*v)).unwrap_or(false)
    }
    /// The user moved the handle.
    pub fn on_moved(&self, f: impl FnMut(f64) + 'static) {
        self.with(|v| ffi::slider_on_moved(v, number(f)));
    }
    pub fn on_pressed_changed(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::slider_on_pressed_changed(v, unit(f)));
    }
}

// ---------------------------------------------------------------------------------------------
// SegmentedControl
// ---------------------------------------------------------------------------------------------

impl Handle<SegmentedControl> {
    pub fn set_items(&self, items: &[&str]) {
        let items = items.iter().map(|s| s.to_string()).collect();
        self.with(|v| ffi::seg_set_items(v, items));
    }
    pub fn count(&self) -> usize {
        self.with(|v| ffi::seg_count(&*v)).unwrap_or(0)
    }
    pub fn current_index(&self) -> i32 {
        self.with(|v| ffi::seg_current(&*v)).unwrap_or(-1)
    }
    pub fn set_current_index(&self, index: i32, animated: bool) {
        self.with(|v| ffi::seg_set_current(v, index, animated));
    }
    /// Whether the selection plate is animating to its new place.
    pub fn is_gliding(&self) -> bool {
        self.with(|v| ffi::seg_is_gliding(&*v)).unwrap_or(false)
    }
    pub fn plate_rect(&self) -> Rect {
        match self.with(|v| ffi::seg_plate_rect(&*v)) {
            Some(r) if r.len() == 4 => Rect::new(r[0], r[1], r[2], r[3]),
            _ => Rect::default(),
        }
    }
    pub fn set_content_height(&self, height: f64) {
        self.with(|v| ffi::seg_set_content_height(v, height));
    }
    pub fn set_plate_inset(&self, inset: f64) {
        self.with(|v| ffi::seg_set_plate_inset(v, inset));
    }
    pub fn set_font_size(&self, size: f64) {
        self.with(|v| ffi::seg_set_font_size(v, size));
    }
    pub fn set_track_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::seg_set_track_color(v, has, argb));
    }
    pub fn padding(&self) -> f64 {
        self.with(|v| ffi::seg_padding(&*v)).unwrap_or(0.0)
    }
    pub fn implicit_item_width(&self, index: usize) -> f64 {
        self.with(|v| ffi::seg_implicit_item_width(&*v, index)).unwrap_or(0.0)
    }
    /// The user chose another segment.
    pub fn on_current_changed(&self, f: impl FnMut(i32) + 'static) {
        self.with(|v| ffi::seg_on_current_changed(v, int(f)));
    }
}

// ---------------------------------------------------------------------------------------------
// ComboBox / RowComboBox
// ---------------------------------------------------------------------------------------------

impl Handle<ComboBox> {
    pub fn set_items(&self, items: &[&str]) {
        let items = items.iter().map(|s| s.to_string()).collect();
        self.with(|v| ffi::combo_set_items(v, items));
    }
    pub fn items(&self) -> Vec<String> {
        self.with(|v| ffi::combo_items(&*v)).unwrap_or_default()
    }
    pub fn current_index(&self) -> i32 {
        self.with(|v| ffi::combo_current(&*v)).unwrap_or(-1)
    }
    pub fn set_current_index(&self, index: i32) {
        self.with(|v| ffi::combo_set_current(v, index));
    }
    pub fn current_text(&self) -> String {
        self.with(|v| ffi::combo_current_text(&*v)).unwrap_or_default()
    }
    /// Theme icon names, one per item.
    pub fn set_item_icons(&self, icons: &[&str]) {
        let icons = icons.iter().map(|s| s.to_string()).collect();
        self.with(|v| ffi::combo_set_item_icons(v, icons));
    }
    /// Show each row in its own font, as a font list does.
    pub fn set_font_preview(&self, preview: bool) {
        self.with(|v| ffi::combo_set_font_preview(v, preview));
    }
    pub fn is_menu_open(&self) -> bool {
        self.with(|v| ffi::combo_is_menu_open(&*v)).unwrap_or(false)
    }
    /// Making a combo box (un)editable destroys its text field: handles from
    /// [`text_field`](Self::text_field) go dead.
    pub fn set_editable(&self, editable: bool) {
        crate::kill_slot(self, "field");
        self.with(|v| ffi::combo_set_editable(v, editable));
    }
    pub fn is_editable(&self) -> bool {
        self.with(|v| ffi::combo_is_editable(&*v)).unwrap_or(false)
    }
    pub fn edit_text(&self) -> String {
        self.with(|v| ffi::combo_edit_text(&*v)).unwrap_or_default()
    }
    pub fn set_edit_text(&self, text: &str) {
        self.with(|v| ffi::combo_set_edit_text(v, text));
    }
    /// The text field of an editable combo box, which dies with the combo box.
    pub fn text_field(&self) -> Option<Handle<TextField>> {
        // SAFETY: the pointer is the combo box's own child; the new handle shares the combo box's
        // liveness, so it is dead when the combo box (and so the field) is.
        let ptr = self.with(|v| unsafe { ffi::combo_field(v) })?;
        let field = crate::handle_for::<TextField>(ptr, &self.alive)?;
        crate::replace_slot(self, "field", &field.alive);
        Some(field)
    }
    /// The user chose a row; the closure gets its index.
    pub fn on_activated(&self, f: impl FnMut(i32) + 'static) {
        self.with(|v| ffi::combo_on_activated(v, int(f)));
    }
    pub fn on_accepted(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::combo_on_accepted(v, unit(f)));
    }
    pub fn on_edit_text_changed(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::combo_on_edit_text_changed(v, unit(f)));
    }
    pub fn on_focus_lost(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::combo_on_focus_lost(v, unit(f)));
    }
}

impl Handle<RowComboBox> {
    pub fn set_items(&self, texts: &[&str]) {
        let texts = texts.iter().map(|s| s.to_string()).collect();
        self.with(|v| ffi::row_combo_set_items(v, texts, Vec::new()));
    }
    /// Rows with a theme icon each: `(text, icon)`.
    pub fn set_items_with_icons(&self, items: &[(&str, &str)]) {
        let texts = items.iter().map(|i| i.0.to_string()).collect();
        let icons = items.iter().map(|i| i.1.to_string()).collect();
        self.with(|v| ffi::row_combo_set_items(v, texts, icons));
    }
    pub fn count(&self) -> i32 {
        self.with(|v| ffi::row_combo_count(&*v)).unwrap_or(0)
    }
    pub fn current_index(&self) -> i32 {
        self.with(|v| ffi::row_combo_current(&*v)).unwrap_or(-1)
    }
    pub fn set_current_index(&self, index: i32) {
        self.with(|v| ffi::row_combo_set_current(v, index));
    }
    pub fn current_text(&self) -> String {
        self.with(|v| ffi::row_combo_current_text(&*v)).unwrap_or_default()
    }
    /// Text shown in place of the current row's; `None` shows the row's own.
    pub fn set_display_text(&self, text: Option<&str>) {
        self.with(|v| ffi::row_combo_set_display_text(v, text.is_some(), text.unwrap_or("")));
    }
    pub fn set_font_preview(&self, preview: bool) {
        self.with(|v| ffi::row_combo_set_font_preview(v, preview));
    }
    pub fn trailing_overhang(&self) -> f64 {
        self.with(|v| ffi::row_combo_trailing_overhang(&*v)).unwrap_or(0.0)
    }
    pub fn on_activated(&self, f: impl FnMut(i32) + 'static) {
        self.with(|v| ffi::row_combo_on_activated(v, int(f)));
    }
}

// ---------------------------------------------------------------------------------------------
// ScrollBar
// ---------------------------------------------------------------------------------------------

impl Handle<ScrollBar> {
    /// Sizes in the bar's direction: the visible `viewport`, the whole `content`, and the
    /// scroll `position` of the viewport's start.
    pub fn set_range(&self, viewport: f64, content: f64, position: f64) {
        self.with(|v| ffi::scrollbar_set_range(v, viewport, content, position));
    }
    pub fn set_moving(&self, moving: bool) {
        self.with(|v| ffi::scrollbar_set_moving(v, moving));
    }
    pub fn set_always_shown(&self, shown: bool) {
        self.with(|v| ffi::scrollbar_set_always_shown(v, shown));
    }
    pub fn set_padding(&self, start: f64, end: f64) {
        self.with(|v| ffi::scrollbar_set_padding(v, start, end));
    }
    /// Whether the content is larger than the viewport.
    pub fn is_needed(&self) -> bool {
        self.with(|v| ffi::scrollbar_is_needed(&*v)).unwrap_or(false)
    }
    /// `None` follows the theme.
    pub fn set_dark_mode(&self, dark: Option<bool>) {
        self.with(|v| ffi::scrollbar_set_dark_mode(v, dark.map_or(-1, i32::from)));
    }
    /// The user dragged the bar; the closure gets the scroll position it asks for.
    pub fn on_position_requested(&self, f: impl FnMut(f64) + 'static) {
        self.with(|v| ffi::scrollbar_on_position_requested(v, number(f)));
    }
}

/// The scroll bar's thickness and inset, logical pixels.
pub const SCROLL_BAR_THICKNESS: f64 = 8.0;
pub const SCROLL_BAR_INSET: f64 = 1.0;

// ---------------------------------------------------------------------------------------------
// RoundImageButton
// ---------------------------------------------------------------------------------------------

impl Handle<RoundImageButton> {
    pub fn set_button_size(&self, size: f64) {
        self.with(|v| ffi::rib_set_button_size(v, size));
    }
    pub fn button_size(&self) -> f64 {
        self.with(|v| ffi::rib_button_size(&*v)).unwrap_or(0.0)
    }
    pub fn set_icon_margins(&self, margins: f64) {
        self.with(|v| ffi::rib_set_icon_margins(v, margins));
    }
    pub fn set_icon_size(&self, size: f64) {
        self.with(|v| ffi::rib_set_icon_size(v, size));
    }
    pub fn icon_size(&self) -> f64 {
        self.with(|v| ffi::rib_icon_size(&*v)).unwrap_or(0.0)
    }
    pub fn set_icon_offset(&self, offset: Point) {
        self.with(|v| ffi::rib_set_icon_offset(v, offset.x, offset.y));
    }
    /// A theme icon by name.
    pub fn set_icon_name(&self, name: &str) {
        self.with(|v| ffi::rib_set_icon_name(v, name));
    }
    pub fn icon_name(&self) -> String {
        self.with(|v| ffi::rib_icon_name(&*v)).unwrap_or_default()
    }
    /// An image by path or URL, instead of a theme icon.
    pub fn set_source(&self, source: &str) {
        self.with(|v| ffi::rib_set_source(v, source));
    }
    pub fn source(&self) -> String {
        self.with(|v| ffi::rib_source(&*v)).unwrap_or_default()
    }
    pub fn set_icon_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::rib_set_icon_color(v, has, argb));
    }
    pub fn set_background_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::rib_set_background_color(v, has, argb));
    }
    pub fn set_hovered_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::rib_set_hovered_color(v, has, argb));
    }
    pub fn set_pressed_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::rib_set_pressed_color(v, has, argb));
    }
    pub fn set_highlighted(&self, highlighted: bool) {
        self.with(|v| ffi::rib_set_highlighted(v, highlighted));
    }
    pub fn is_highlighted(&self) -> bool {
        self.with(|v| ffi::rib_is_highlighted(&*v)).unwrap_or(false)
    }
    pub fn set_checked(&self, checked: bool) {
        self.with(|v| ffi::rib_set_checked(v, checked));
    }
    pub fn is_checked(&self) -> bool {
        self.with(|v| ffi::rib_is_checked(&*v)).unwrap_or(false)
    }
    pub fn set_icon_opacity(&self, opacity: Option<f64>) {
        self.with(|v| ffi::rib_set_icon_opacity(v, opacity.is_some(), opacity.unwrap_or(1.0)));
    }
    pub fn is_pressed(&self) -> bool {
        self.with(|v| ffi::rib_is_pressed(&*v)).unwrap_or(false)
    }
    pub fn on_clicked(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::rib_on_clicked(v, unit(f)));
    }
}

// ---------------------------------------------------------------------------------------------
// HeaderButton and groups
// ---------------------------------------------------------------------------------------------

impl Handle<HeaderButton> {
    pub fn set_artwork(&self, artwork: &str) {
        self.with(|v| ffi::hb_set_artwork(v, artwork));
    }
    pub fn artwork(&self) -> String {
        self.with(|v| ffi::hb_artwork(&*v)).unwrap_or_default()
    }
    /// One of the toolkit's glyphs, tinted like the header.
    pub fn set_glyph(&self, name: &str, size: f64) {
        self.with(|v| ffi::hb_set_glyph(v, name, size));
    }
    pub fn set_checked(&self, checked: bool) {
        self.with(|v| ffi::hb_set_checked(v, checked));
    }
    pub fn is_checked(&self) -> bool {
        self.with(|v| ffi::hb_is_checked(&*v)).unwrap_or(false)
    }
    pub fn set_highlighted(&self, highlighted: bool) {
        self.with(|v| ffi::hb_set_highlighted(v, highlighted));
    }
    /// Alpha of the hover and press plates, as `(hovered, pressed)` for a light and a dark header.
    pub fn set_plate_alphas(&self, light: (f64, f64), dark: (f64, f64)) {
        self.with(|v| ffi::hb_set_plate_alphas(v, light.0, light.1, dark.0, dark.1));
    }
    pub fn set_glyph_color(&self, color: Option<Color>) {
        let (has, argb) = opt(color);
        self.with(|v| ffi::hb_set_glyph_color(v, has, argb));
    }
    pub fn set_window_control(&self, window_control: bool) {
        self.with(|v| ffi::hb_set_window_control(v, window_control));
    }
    pub fn set_group_hovered(&self, hovered: bool) {
        self.with(|v| ffi::hb_set_group_hovered(v, hovered));
    }
    pub fn set_segment(&self, segment: bool) {
        self.with(|v| ffi::hb_set_segment(v, segment));
    }
    pub fn on_clicked(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::hb_on_clicked(v, unit(f)));
    }
}

fn child_of<K, C>(parent: &Handle<K>, ptr: Option<*mut ffi::View>) -> Option<Handle<C>> {
    crate::handle_for(ptr?, &parent.alive)
}

impl_handle! { [HeaderButtonGroup, NavigationButtons] {
    /// Number of buttons in the group.
    pub fn button_count(&self) -> usize {
        self.with(|v| ffi::hbg_count(&*v)).unwrap_or(0)
    }
    /// The button at `index`, which dies with the group.
    pub fn button_at(&self, index: usize) -> Option<Handle<HeaderButton>> {
        // SAFETY: the button is the group's own child; the handle shares the group's liveness.
        child_of(self, self.with(|v| unsafe { ffi::hbg_button(v, index) }))
    }
} }

impl Handle<HeaderButtonGroup> {
    /// Adds a button showing one of the toolkit's glyphs.
    pub fn add_button(&self, glyph: &str, glyph_size: f64) -> Option<Handle<HeaderButton>> {
        // SAFETY: as for `button_at`.
        child_of(self, self.with(|v| unsafe { ffi::hbg_add_button(v, glyph, glyph_size) }))
    }
}

impl Handle<NavigationButtons> {
    pub fn back(&self) -> Option<Handle<HeaderButton>> {
        // SAFETY: as for `button_at`.
        child_of(self, self.with(|v| unsafe { ffi::nav_back(v) }))
    }
    pub fn forward(&self) -> Option<Handle<HeaderButton>> {
        // SAFETY: as for `button_at`.
        child_of(self, self.with(|v| unsafe { ffi::nav_forward(v) }))
    }
}
