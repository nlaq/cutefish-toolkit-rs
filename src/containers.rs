//! Containers and structural views: the common `View` API, layouts (`Grid`, `RowLayout`,
//! `ColumnLayout`, `GridLayout`), `ScrollView`, `ListView`, `HeaderBackdrop`, `SidebarDivider`,
//! `TabBar` (the toolkit's `WindowTabBar`), `WindowHeader`, `ImageView`, `IconImage` and
//! `ZoomView` (`ZoomableImageView`).
//!
//! Safety notes. Children can only be taken out of the plain layouts (`Column`, `Row`, `Grid`
//! and the cell layouts); the other views keep internal children the toolkit points to. A
//! `ScrollView` that has a `HeaderBackdrop` beside it stays where it is. The rows of a
//! `ListView` belong to the list and live as long as it does.

use std::pin::Pin;

use cxx::UniquePtr;

use crate::{Column, Container, Handle, Margins, Point, Rect, Root, Row, Size};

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

#[cxx::bridge(namespace = "cutefish_rs_containers")]
mod ffi {
    extern "Rust" {
        type UnitCb;
        type F64Cb;
        type IntCb;
        type IntIntCb;
        type IntPointCb;
        type IntStrCb;
        type PointCb;
        type FactoryCb;
        type BindCb;
        fn call_unit(cb: &mut UnitCb);
        fn call_f64(cb: &mut F64Cb, v: f64);
        fn call_int(cb: &mut IntCb, v: i32);
        fn call_int_int(cb: &mut IntIntCb, a: i32, b: i32);
        fn call_int_point(cb: &mut IntPointCb, i: i32, x: f64, y: f64);
        fn call_int_str(cb: &mut IntStrCb, i: i32, s: &str);
        fn call_point(cb: &mut PointCb, x: f64, y: f64);
        fn call_factory(cb: &mut FactoryCb) -> UniquePtr<View>;
        fn call_bind(cb: &mut BindCb, item: Pin<&mut View>, row: usize);
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/containers_shim.h");

        #[namespace = "cutefish::ui"]
        type View = crate::ffi::View;

        fn make(kind: i32, a: i32, b: i32) -> UniquePtr<View>;
        fn make_sidebar_divider(minimum: f64, maximum: f64, default_width: f64) -> UniquePtr<View>;
        fn make_window_header(height: f64) -> UniquePtr<View>;
        fn make_image_view(path: &str) -> UniquePtr<View>;
        fn make_icon_image(name: &str, pixels: i32) -> UniquePtr<View>;
        fn view_name(view: &View) -> String;
        fn view_set_name(view: Pin<&mut View>, a1: &str);
        fn view_child_count(view: &View) -> usize;
        unsafe fn view_child_at(view: Pin<&mut View>, index: usize) -> *mut View;
        fn view_take_child(parent: Pin<&mut View>, child: Pin<&mut View>) -> UniquePtr<View>;
        fn view_raise_child(parent: Pin<&mut View>, child: Pin<&mut View>);
        fn view_geometry(view: &View) -> Vec<f64>;
        fn view_set_geometry(view: Pin<&mut View>, x: f64, y: f64, width: f64, height: f64);
        fn view_is_visible(view: &View) -> bool;
        fn view_clips_children(view: &View) -> bool;
        fn view_set_clips_children(view: Pin<&mut View>, a1: bool);
        fn view_set_child_clip_radius(view: Pin<&mut View>, a1: f64);
        fn view_opacity(view: &View) -> f64;
        fn view_set_opacity(view: Pin<&mut View>, a1: f64);
        fn view_transform(view: &View) -> Vec<f64>;
        fn view_set_transform(view: Pin<&mut View>, tx: f64, ty: f64, scale: f64);
        fn view_has_opaque_layer(view: &View) -> bool;
        fn view_set_opaque_layer(view: Pin<&mut View>, a1: bool);
        fn view_keeps_layer_on_resize(view: &View) -> bool;
        fn view_set_keeps_layer_on_resize(view: Pin<&mut View>, a1: bool);
        fn view_scroll_painted(view: Pin<&mut View>, x: f64, y: f64, width: f64, height: f64, dx: f64, dy: f64);
        fn view_visual_rect(view: &View) -> Vec<f64>;
        fn view_is_enabled(view: &View) -> bool;
        fn view_is_layered(view: &View) -> bool;
        fn view_accepts_focus(view: &View) -> bool;
        fn view_has_focus(view: &View) -> bool;
        fn view_has_visible_focus(view: &View) -> bool;
        fn view_set_focus(view: Pin<&mut View>, reason: i32);
        fn view_set_click_focus_only(view: Pin<&mut View>, a1: bool);
        fn view_is_click_focus_only(view: &View) -> bool;
        fn view_set_moves_window(view: Pin<&mut View>, a1: bool);
        fn view_moves_window(view: &View) -> bool;
        fn view_set_cursor_shape(view: Pin<&mut View>, shape: i32);
        fn view_cursor_shape(view: &View) -> i32;
        fn view_layout_hints(view: &View) -> Vec<f64>;
        fn view_set_layout_hints(view: Pin<&mut View>, hints: &[f64]);
        fn view_size_hint(view: &View) -> Vec<f64>;
        fn view_height_for_width(view: &View, width: f64) -> f64;
        fn view_preferred_size(view: &View) -> Vec<f64>;
        fn view_request_layout(view: Pin<&mut View>);
        fn view_request_paint(view: Pin<&mut View>);
        fn view_request_paint_rect(view: Pin<&mut View>, x: f64, y: f64, width: f64, height: f64);
        fn view_measurement_generation(view: &View) -> u64;
        fn view_map_from_window(view: &View, x: f64, y: f64) -> Vec<f64>;
        fn view_map_to_window(view: &View, x: f64, y: f64) -> Vec<f64>;
        fn view_set_tracks_hover(view: Pin<&mut View>, a1: bool);
        fn view_tracks_hover(view: &View) -> bool;
        fn view_is_hovered(view: &View) -> bool;
        fn box_spacing(view: &View) -> f64;
        fn box_margins(view: &View) -> Vec<f64>;
        fn box_is_vertical(view: &View) -> bool;
        unsafe fn box_add_stretch(view: Pin<&mut View>, stretch: f64) -> *mut View;
        fn grid_set_columns(view: Pin<&mut View>, a1: i32);
        fn grid_columns(view: &View) -> i32;
        fn grid_set_column_spacing(view: Pin<&mut View>, a1: f64);
        fn grid_set_row_spacing(view: Pin<&mut View>, a1: f64);
        fn grid_set_margins(view: Pin<&mut View>, l: f64, t: f64, r: f64, b: f64);
        fn cell_set_spacing(view: Pin<&mut View>, a1: f64);
        fn cell_set_row_spacing(view: Pin<&mut View>, a1: f64);
        fn cell_set_column_spacing(view: Pin<&mut View>, a1: f64);
        fn cell_set_padding(view: Pin<&mut View>, l: f64, t: f64, r: f64, b: f64);
        fn cell_padding(view: &View) -> Vec<f64>;
        fn cell_horizontal_extent(view: &View) -> Vec<f64>;
        fn cell_vertical_extent(view: &View, width: f64) -> Vec<f64>;
        fn cell_set_columns(view: Pin<&mut View>, a1: i32);
        fn scroll_set_content(view: Pin<&mut View>, content: UniquePtr<View>);
        unsafe fn scroll_content(view: Pin<&mut View>) -> *mut View;
        fn scroll_set_directions(view: Pin<&mut View>, horizontal: bool, vertical: bool);
        fn scroll_set_elastic(view: Pin<&mut View>, a1: bool);
        fn scroll_set_paged(view: Pin<&mut View>, a1: bool);
        fn scroll_set_vertical_bar_padding(view: Pin<&mut View>, top: f64, bottom: f64);
        fn scroll_set_corner_radius(view: Pin<&mut View>, a1: f64);
        fn scroll_set_bottom_corner_radius(view: Pin<&mut View>, a1: f64);
        fn scroll_set_bars_below_content(view: Pin<&mut View>, a1: bool);
        fn scroll_set_vertical_bar_policy(view: Pin<&mut View>, policy: i32);
        fn scroll_position(view: &View) -> Vec<f64>;
        fn scroll_set_position(view: Pin<&mut View>, x: f64, y: f64);
        fn scroll_ensure_visible(view: Pin<&mut View>, x: f64, y: f64, width: f64, height: f64);
        fn scroll_content_size(view: &View) -> Vec<f64>;
        fn scroll_on_scrolled(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn list_set_factory(view: Pin<&mut View>, create: Box<FactoryCb>, bind: Box<BindCb>);
        fn list_set_row_count(view: Pin<&mut View>, a1: usize);
        fn list_row_count(view: &View) -> usize;
        fn list_set_row_height(view: Pin<&mut View>, a1: f64);
        fn list_row_height(view: &View) -> f64;
        fn list_set_spacing(view: Pin<&mut View>, a1: f64);
        fn list_set_margins(view: Pin<&mut View>, l: f64, t: f64, r: f64, b: f64);
        fn list_reload(view: Pin<&mut View>);
        unsafe fn list_item_for_row(view: Pin<&mut View>, row: usize) -> *mut View;
        fn list_row_rect(view: &View, row: usize) -> Vec<f64>;
        fn list_scroll_to_row(view: Pin<&mut View>, row: usize);
        unsafe fn backdrop_add(parent: Pin<&mut View>, scroll: Pin<&mut View>, edge: i32) -> *mut View;
        fn backdrop_set_separator_visible(view: Pin<&mut View>, a1: bool);
        fn backdrop_set_base_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn backdrop_set_tint_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn divider_minimum_width(view: &View) -> f64;
        fn divider_maximum_width(view: &View) -> f64;
        fn divider_default_width(view: &View) -> f64;
        fn divider_set_sidebar_width(view: Pin<&mut View>, a1: f64);
        fn divider_sidebar_width(view: &View) -> f64;
        fn divider_on_resized(view: Pin<&mut View>, a1: Box<F64Cb>);
        fn divider_on_finished(view: Pin<&mut View>, a1: Box<F64Cb>);
        fn tabs_count(view: &View) -> i32;
        fn tabs_insert(view: Pin<&mut View>, index: i32, title: &str);
        fn tabs_remove(view: Pin<&mut View>, index: i32);
        fn tabs_move(view: Pin<&mut View>, from: i32, to: i32);
        fn tabs_set_title(view: Pin<&mut View>, index: i32, title: &str);
        fn tabs_title(view: &View, index: i32) -> String;
        fn tabs_set_modified(view: Pin<&mut View>, index: i32, modified: bool);
        fn tabs_current(view: &View) -> i32;
        fn tabs_set_current(view: Pin<&mut View>, index: i32);
        fn tabs_set_text_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn tabs_set_dark_mode(view: Pin<&mut View>, mode: i32);
        fn tabs_set_tab_width_range(view: Pin<&mut View>, minimum: f64, maximum: f64);
        fn tabs_set_track_insets(view: Pin<&mut View>, l: f64, t: f64, r: f64, b: f64);
        fn tabs_set_pressed_feedback(view: Pin<&mut View>, a1: bool);
        fn tabs_set_lone_tab_draggable(view: Pin<&mut View>, a1: bool);
        fn tabs_set_spring_load_index(view: Pin<&mut View>, a1: i32);
        fn tabs_track_width(view: &View) -> f64;
        fn tabs_tab_rect(view: &View, index: i32) -> Vec<f64>;
        fn tabs_index_at(view: &View, x: f64, y: f64) -> i32;
        fn tabs_start_rename(view: Pin<&mut View>, index: i32);
        fn tabs_begin_incoming(view: Pin<&mut View>, title: &str, x: f64);
        fn tabs_set_incoming_x(view: Pin<&mut View>, x: f64);
        fn tabs_end_incoming(view: Pin<&mut View>, dropped: bool);
        fn tabs_incoming_index(view: &View) -> i32;
        fn tabs_cancel_detach(view: Pin<&mut View>);
        fn tabs_on_current_changed(view: Pin<&mut View>, a1: Box<IntCb>);
        fn tabs_on_close_requested(view: Pin<&mut View>, a1: Box<IntCb>);
        fn tabs_on_move_requested(view: Pin<&mut View>, a1: Box<IntIntCb>);
        fn tabs_on_detach_requested(view: Pin<&mut View>, a1: Box<IntPointCb>);
        fn tabs_on_rename_requested(view: Pin<&mut View>, a1: Box<IntStrCb>);
        fn tabs_on_context_menu_requested(view: Pin<&mut View>, a1: Box<IntPointCb>);
        fn header_set_content(view: Pin<&mut View>, content: UniquePtr<View>);
        unsafe fn header_content(view: Pin<&mut View>) -> *mut View;
        fn header_set_minimize_visible(view: Pin<&mut View>, a1: bool);
        fn header_set_maximize_visible(view: Pin<&mut View>, a1: bool);
        fn header_set_minimize_enabled(view: Pin<&mut View>, a1: bool);
        fn header_set_maximize_enabled(view: Pin<&mut View>, a1: bool);
        fn header_set_close_visible(view: Pin<&mut View>, a1: bool);
        fn header_toggle_maximized(view: Pin<&mut View>);
        fn header_set_close_only(view: Pin<&mut View>, a1: bool);
        fn header_set_button_margin(view: Pin<&mut View>, a1: f64);
        fn header_set_buttons_centered(view: Pin<&mut View>, a1: bool);
        fn header_set_button_size(view: Pin<&mut View>, a1: f64);
        fn header_set_content_under_buttons(view: Pin<&mut View>, a1: bool);
        fn header_leading_inset(view: &View) -> f64;
        fn header_buttons_top(view: &View) -> f64;
        fn image_set_source(view: Pin<&mut View>, a1: &str);
        fn image_source(view: &View) -> String;
        fn image_set_thumbnail(view: Pin<&mut View>, a1: bool);
        fn image_set_pixels(view: Pin<&mut View>, width: i32, height: i32, argb: &[u32], stride: usize, premultiplied: bool, device_pixel_ratio: f64);
        fn image_set_fill_mode(view: Pin<&mut View>, a1: i32);
        fn image_fill_mode(view: &View) -> i32;
        fn image_set_source_size(view: Pin<&mut View>, width: f64, height: f64);
        fn image_set_auto_transform(view: Pin<&mut View>, a1: bool);
        fn image_set_corner_radius(view: Pin<&mut View>, radius: f64, continuous: bool);
        fn image_set_smooth(view: Pin<&mut View>, a1: bool);
        fn image_set_mipmap(view: Pin<&mut View>, a1: bool);
        fn image_set_quarter_turns(view: Pin<&mut View>, a1: i32);
        fn image_set_rendering(view: Pin<&mut View>, a1: i32);
        fn image_on_status_changed(view: Pin<&mut View>, a1: Box<IntCb>);
        fn image_status(view: &View) -> i32;
        fn icon_set_name(view: Pin<&mut View>, a1: &str);
        fn icon_name(view: &View) -> String;
        fn icon_set_pixels(view: Pin<&mut View>, a1: i32);
        fn icon_set_fallback_name(view: Pin<&mut View>, a1: &str);
        fn icon_preload(name: &str, pixels: i32) -> bool;
        fn zoom_set_image(view: Pin<&mut View>, path: &str, readable: bool, width: i32, height: i32, animated: bool, vector: bool, prepared_width: f64, prepared_height: f64, ratio: f64);
        fn zoom_is_loading(view: &View) -> bool;
        fn zoom_has_failed(view: &View) -> bool;
        fn zoom_is_zoomed(view: &View) -> bool;
        fn zoom_zoom(view: &View) -> f64;
        fn zoom_image_point(view: &View, x: f64, y: f64) -> Vec<f64>;
        fn zoom_set_quarter_turns(view: Pin<&mut View>, a1: i32);
        fn zoom_quarter_turns(view: &View) -> i32;
        fn zoom_set_zoom_and_position(view: Pin<&mut View>, zoom: f64, x: f64, y: f64);
        fn zoom_zoom_by(view: Pin<&mut View>, factor: f64, x: f64, y: f64, animate: bool);
        fn zoom_zoom_to(view: Pin<&mut View>, target: f64, x: f64, y: f64, animate: bool);
        fn zoom_zoom_to_fit(view: Pin<&mut View>);
        fn zoom_zoom_to_actual_size(view: Pin<&mut View>);
        fn zoom_center(view: &View) -> Vec<f64>;
        fn zoom_set_top_inset(view: Pin<&mut View>, a1: f64);
        fn zoom_top_inset(view: &View) -> f64;
        fn zoom_on_status_changed(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn zoom_on_context_menu_requested(view: Pin<&mut View>, a1: Box<PointCb>);
    }
}

fn guard<R>(f: impl FnOnce() -> R) -> R {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => {
            eprintln!("cutefish-toolkit: a callback panicked; aborting");
            std::process::abort();
        }
    }
}

pub(crate) struct UnitCb(Box<dyn FnMut()>);
pub(crate) struct F64Cb(Box<dyn FnMut(f64)>);
pub(crate) struct IntCb(Box<dyn FnMut(i32)>);
pub(crate) struct IntIntCb(Box<dyn FnMut(i32, i32)>);
pub(crate) struct IntPointCb(Box<dyn FnMut(i32, Point)>);
pub(crate) struct IntStrCb(Box<dyn FnMut(i32, &str)>);
pub(crate) struct PointCb(Box<dyn FnMut(Point)>);
pub(crate) struct FactoryCb(Box<dyn FnMut() -> UniquePtr<ffi::View>>);
pub(crate) struct BindCb(Box<dyn FnMut(*mut ffi::View, usize)>);

fn call_unit(cb: &mut UnitCb) {
    guard(|| (cb.0)())
}
fn call_f64(cb: &mut F64Cb, v: f64) {
    guard(|| (cb.0)(v))
}
fn call_int(cb: &mut IntCb, v: i32) {
    guard(|| (cb.0)(v))
}
fn call_int_int(cb: &mut IntIntCb, a: i32, b: i32) {
    guard(|| (cb.0)(a, b))
}
fn call_int_point(cb: &mut IntPointCb, i: i32, x: f64, y: f64) {
    guard(|| (cb.0)(i, Point::new(x, y)))
}
fn call_int_str(cb: &mut IntStrCb, i: i32, s: &str) {
    guard(|| (cb.0)(i, s))
}
fn call_point(cb: &mut PointCb, x: f64, y: f64) {
    guard(|| (cb.0)(Point::new(x, y)))
}
fn call_factory(cb: &mut FactoryCb) -> UniquePtr<ffi::View> {
    guard(|| (cb.0)())
}
fn call_bind(cb: &mut BindCb, item: Pin<&mut ffi::View>, row: usize) {
    // SAFETY: only the address is kept; the reference is not used again.
    let ptr = unsafe { item.get_unchecked_mut() } as *mut ffi::View;
    guard(|| (cb.0)(ptr, row))
}

fn unit(f: impl FnMut() + 'static) -> Box<UnitCb> {
    Box::new(UnitCb(Box::new(f)))
}
fn f64cb(f: impl FnMut(f64) + 'static) -> Box<F64Cb> {
    Box::new(F64Cb(Box::new(f)))
}
fn intcb(f: impl FnMut(i32) + 'static) -> Box<IntCb> {
    Box::new(IntCb(Box::new(f)))
}

fn pt(v: Vec<f64>) -> Point {
    Point::new(v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0))
}
fn sz(v: Vec<f64>) -> Size {
    Size::new(v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0))
}
fn rc(v: Vec<f64>) -> Rect {
    let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
    Rect::new(g(0), g(1), g(2), g(3))
}
fn mg(v: Vec<f64>) -> Margins {
    let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
    Margins::new(g(0), g(1), g(2), g(3))
}

// ---------------------------------------------------------------------------------------------
// Markers and enums
// ---------------------------------------------------------------------------------------------

/// A view whose kind is not known (children of a container, rows made by the toolkit).
pub struct AnyView;
pub struct Grid;
pub struct RowLayout;
pub struct ColumnLayout;
pub struct GridLayout;
pub struct ScrollView;
pub struct ListView;
pub struct ZoomView;
pub struct HeaderBackdrop;
pub struct SidebarDivider;
pub struct TabBar;
pub struct WindowHeader;
pub struct ImageView;
pub struct IconImage;

impl Container for Grid {}
impl Container for RowLayout {}
impl Container for ColumnLayout {}
impl Container for GridLayout {}

/// Views that scroll: they share the scroll methods.
pub trait Scrolls {}
impl Scrolls for ScrollView {}
impl Scrolls for ListView {}
impl Scrolls for ZoomView {}

int_enum!(Alignment { Default = 0, Start = 1, Center = 2, End = 3 });
int_enum!(FocusReason { Mouse = 0, Keyboard = 1, Other = 2 });
int_enum!(BarPolicy { AsNeeded = 0, AlwaysOn = 1, AlwaysOff = 2 });
int_enum!(Edge { Top = 0, Bottom = 1 });
int_enum!(FillMode { Stretch = 0, PreserveAspectFit = 1, PreserveAspectCrop = 2, Pad = 3 });
int_enum!(ImageStatus { Null = 0, Loading = 1, Ready = 2, Error = 3 });
int_enum!(ImageRendering { Direct = 0, MaskedLayer = 1 });
int_enum!(CursorShape {
    Default = 0, Pointer = 1, Text = 2, Move = 3, Grab = 4, Grabbing = 5, NotAllowed = 6,
    ResizeHorizontal = 7, ResizeVertical = 8, Blank = 9, Crosshair = 10, Copy = 11,
    ContextMenu = 12, Help = 13, Progress = 14, Wait = 15, Cell = 16, VerticalText = 17,
    Alias = 18, NoDrop = 19, AllScroll = 20, ColumnResize = 21, RowResize = 22,
    ResizeNorth = 23, ResizeEast = 24, ResizeSouth = 25, ResizeWest = 26, ResizeNorthEast = 27,
    ResizeNorthWest = 28, ResizeSouthEast = 29, ResizeSouthWest = 30,
    ResizeNorthEastSouthWest = 31, ResizeNorthWestSouthEast = 32, ZoomIn = 33, ZoomOut = 34,
    Image = 35,
});

/// How a view wants to be laid out by its parent (`-1` means unset for sizes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutHints {
    pub fill_width: bool,
    pub fill_height: bool,
    pub stretch: f64,
    pub alignment: Alignment,
    pub preferred: Size,
    pub minimum: Size,
    pub maximum: Size,
    pub horizontal_alignment: Alignment,
    pub vertical_alignment: Alignment,
    pub margins: Margins,
    pub fallback: Size,
}

impl LayoutHints {
    fn from_vec(v: &[f64]) -> Option<LayoutHints> {
        if v.len() < 18 {
            return None;
        }
        Some(LayoutHints {
            fill_width: v[0] != 0.0,
            fill_height: v[1] != 0.0,
            stretch: v[2],
            alignment: Alignment::from_i32(v[3] as i32),
            preferred: Size::new(v[4], v[5]),
            minimum: Size::new(v[6], v[7]),
            maximum: Size::new(v[8], v[9]),
            horizontal_alignment: Alignment::from_i32(v[10] as i32),
            vertical_alignment: Alignment::from_i32(v[11] as i32),
            margins: Margins::new(v[12], v[13], v[14], v[15]),
            fallback: Size::new(v[16], v[17]),
        })
    }
    fn to_vec(self) -> Vec<f64> {
        vec![
            self.fill_width as i32 as f64,
            self.fill_height as i32 as f64,
            self.stretch,
            self.alignment as i32 as f64,
            self.preferred.width,
            self.preferred.height,
            self.minimum.width,
            self.minimum.height,
            self.maximum.width,
            self.maximum.height,
            self.horizontal_alignment as i32 as f64,
            self.vertical_alignment as i32 as f64,
            self.margins.left,
            self.margins.top,
            self.margins.right,
            self.margins.bottom,
            self.fallback.width,
            self.fallback.height,
        ]
    }
}

/// Minimum, preferred and maximum length of a cell layout along one axis.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extent {
    pub minimum: f64,
    pub preferred: f64,
    pub maximum: f64,
}

fn extent(v: Vec<f64>) -> Extent {
    let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
    Extent { minimum: g(0), preferred: g(1), maximum: g(2) }
}

// ---------------------------------------------------------------------------------------------
// Constructors
// ---------------------------------------------------------------------------------------------

impl<K: Container> Handle<K> {
    pub fn grid(&self, columns: i32) -> Handle<Grid> {
        self.child(ffi::make(0, columns, 0))
    }
    pub fn row_layout(&self) -> Handle<RowLayout> {
        self.child(ffi::make(1, 0, 0))
    }
    pub fn column_layout(&self) -> Handle<ColumnLayout> {
        self.child(ffi::make(2, 0, 0))
    }
    /// `columns` of `-1` lets the layout decide.
    pub fn grid_layout(&self, columns: i32) -> Handle<GridLayout> {
        self.child(ffi::make(3, columns, 0))
    }
    pub fn scroll_view(&self) -> Handle<ScrollView> {
        self.child(ffi::make(4, 0, 0))
    }
    pub fn list_view(&self) -> Handle<ListView> {
        self.child(ffi::make(5, 0, 0))
    }
    pub fn tab_bar(&self) -> Handle<TabBar> {
        self.child(ffi::make(6, 0, 0))
    }
    pub fn zoom_view(&self) -> Handle<ZoomView> {
        self.child(ffi::make(7, 0, 0))
    }
    pub fn sidebar_divider(&self, minimum: f64, maximum: f64, default_width: f64) -> Handle<SidebarDivider> {
        self.child(ffi::make_sidebar_divider(minimum, maximum, default_width))
    }
    pub fn window_header(&self, height: f64) -> Handle<WindowHeader> {
        self.child(ffi::make_window_header(height))
    }
    pub fn image_view(&self, path: &str) -> Handle<ImageView> {
        self.child(ffi::make_image_view(path))
    }
    pub fn icon_image(&self, name: &str, pixels: i32) -> Handle<IconImage> {
        self.child(ffi::make_icon_image(name, pixels))
    }

    /// A blurred, fading backdrop over `scroll` (which must be a child of this container), for a
    /// header or footer. The scroll view cannot be removed afterwards.
    pub fn header_backdrop<S: Scrolls>(&self, scroll: &Handle<S>, edge: Edge) -> Option<Handle<HeaderBackdrop>> {
        let ptr = self.with(|p| scroll.with(|s| unsafe { ffi::backdrop_add(p, s, edge as i32) }))??;
        crate::handle_for(ptr, &self.alive)
    }

    /// Takes a child out, with its subtree, so it can be added elsewhere. Only the plain layouts
    /// allow it; `None` otherwise or when `child` is not a child of this view.
    pub fn remove<C>(&self, child: &Handle<C>) -> Option<Root<C>> {
        let taken = self.with(|p| child.with(|c| ffi::view_take_child(p, c)))??;
        if taken.is_null() {
            return None;
        }
        Some(Root::from_view(taken))
    }

    /// Moves a child to the front of the stacking order.
    pub fn raise_child<C>(&self, child: &Handle<C>) {
        self.with(|p| child.with(|c| ffi::view_raise_child(p, c)));
    }
}

macro_rules! root_new {
    ($($k:ident => $e:expr;)*) => {$(
        impl $k {
            /// A view that is not in a window yet.
            #[allow(clippy::new_ret_no_self)]
            pub fn new() -> Root<$k> {
                Root::from_view($e)
            }
        }
    )*};
}
root_new! {
    RowLayout => ffi::make(1, 0, 0);
    ColumnLayout => ffi::make(2, 0, 0);
    ScrollView => ffi::make(4, 0, 0);
    ListView => ffi::make(5, 0, 0);
    TabBar => ffi::make(6, 0, 0);
    ZoomView => ffi::make(7, 0, 0);
}
impl Grid {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(columns: i32) -> Root<Grid> {
        Root::from_view(ffi::make(0, columns, 0))
    }
}
impl GridLayout {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(columns: i32) -> Root<GridLayout> {
        Root::from_view(ffi::make(3, columns, 0))
    }
}
impl WindowHeader {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(height: f64) -> Root<WindowHeader> {
        Root::from_view(ffi::make_window_header(height))
    }
}

// ---------------------------------------------------------------------------------------------
// Every view
// ---------------------------------------------------------------------------------------------

impl<K> Handle<K> {
    pub fn name(&self) -> String {
        self.with(|v| ffi::view_name(&*v)).unwrap_or_default()
    }
    pub fn set_name(&self, name: &str) {
        self.with(|v| ffi::view_set_name(v, name));
    }
    pub fn child_count(&self) -> usize {
        self.with(|v| ffi::view_child_count(&*v)).unwrap_or(0)
    }
    /// A child by position, of unknown kind. Views the toolkit keeps for itself are included.
    pub fn child_at(&self, index: usize) -> Option<Handle<AnyView>> {
        let ptr = self.with(|v| unsafe { ffi::view_child_at(v, index) })?;
        crate::handle_for(ptr, &self.alive)
    }
    /// Position and size in the parent.
    pub fn geometry(&self) -> Rect {
        self.with(|v| rc(ffi::view_geometry(&*v))).unwrap_or_default()
    }
    /// Layouts normally set this; use it for a view outside any layout.
    pub fn set_geometry(&self, rect: Rect) {
        self.with(|v| ffi::view_set_geometry(v, rect.x, rect.y, rect.width, rect.height));
    }
    pub fn is_visible(&self) -> bool {
        self.with(|v| ffi::view_is_visible(&*v)).unwrap_or(false)
    }
    pub fn is_enabled(&self) -> bool {
        self.with(|v| ffi::view_is_enabled(&*v)).unwrap_or(false)
    }
    pub fn clips_children(&self) -> bool {
        self.with(|v| ffi::view_clips_children(&*v)).unwrap_or(false)
    }
    pub fn set_clips_children(&self, clips: bool) {
        self.with(|v| ffi::view_set_clips_children(v, clips));
    }
    pub fn set_child_clip_radius(&self, radius: f64) {
        self.with(|v| ffi::view_set_child_clip_radius(v, radius));
    }
    pub fn opacity(&self) -> f64 {
        self.with(|v| ffi::view_opacity(&*v)).unwrap_or(1.0)
    }
    pub fn set_opacity(&self, opacity: f64) {
        self.with(|v| ffi::view_set_opacity(v, opacity));
    }
    /// Translation and uniform scale applied to the view and its children.
    pub fn transform(&self) -> (Point, f64) {
        self.with(|v| {
            let t = ffi::view_transform(&*v);
            (Point::new(t[0], t[1]), t[2])
        })
        .unwrap_or((Point::default(), 1.0))
    }
    pub fn set_transform(&self, translation: Point, scale: f64) {
        self.with(|v| ffi::view_set_transform(v, translation.x, translation.y, scale));
    }
    pub fn has_opaque_layer(&self) -> bool {
        self.with(|v| ffi::view_has_opaque_layer(&*v)).unwrap_or(false)
    }
    pub fn set_opaque_layer(&self, opaque: bool) {
        self.with(|v| ffi::view_set_opaque_layer(v, opaque));
    }
    pub fn keeps_layer_on_resize(&self) -> bool {
        self.with(|v| ffi::view_keeps_layer_on_resize(&*v)).unwrap_or(false)
    }
    pub fn set_keeps_layer_on_resize(&self, keeps: bool) {
        self.with(|v| ffi::view_set_keeps_layer_on_resize(v, keeps));
    }
    pub fn is_layered(&self) -> bool {
        self.with(|v| ffi::view_is_layered(&*v)).unwrap_or(false)
    }
    /// Moves already painted pixels of `rect` by (`dx`, `dy`) instead of repainting them.
    pub fn scroll_painted(&self, rect: Rect, dx: f64, dy: f64) {
        self.with(|v| ffi::view_scroll_painted(v, rect.x, rect.y, rect.width, rect.height, dx, dy));
    }
    /// What the view paints, which can be larger than its geometry (shadows).
    pub fn visual_rect(&self) -> Rect {
        self.with(|v| rc(ffi::view_visual_rect(&*v))).unwrap_or_default()
    }
    pub fn accepts_focus(&self) -> bool {
        self.with(|v| ffi::view_accepts_focus(&*v)).unwrap_or(false)
    }
    pub fn has_focus(&self) -> bool {
        self.with(|v| ffi::view_has_focus(&*v)).unwrap_or(false)
    }
    pub fn has_visible_focus(&self) -> bool {
        self.with(|v| ffi::view_has_visible_focus(&*v)).unwrap_or(false)
    }
    pub fn set_focus(&self, reason: FocusReason) {
        self.with(|v| ffi::view_set_focus(v, reason as i32));
    }
    pub fn set_click_focus_only(&self, click_only: bool) {
        self.with(|v| ffi::view_set_click_focus_only(v, click_only));
    }
    pub fn is_click_focus_only(&self) -> bool {
        self.with(|v| ffi::view_is_click_focus_only(&*v)).unwrap_or(false)
    }
    /// Dragging this view drags the window (a title area).
    pub fn set_moves_window(&self, moves: bool) {
        self.with(|v| ffi::view_set_moves_window(v, moves));
    }
    pub fn moves_window(&self) -> bool {
        self.with(|v| ffi::view_moves_window(&*v)).unwrap_or(false)
    }
    pub fn set_cursor_shape(&self, shape: CursorShape) {
        self.with(|v| ffi::view_set_cursor_shape(v, shape as i32));
    }
    pub fn cursor_shape(&self) -> CursorShape {
        self.with(|v| CursorShape::from_i32(ffi::view_cursor_shape(&*v))).unwrap_or(CursorShape::Default)
    }
    pub fn layout_hints(&self) -> Option<LayoutHints> {
        self.with(|v| LayoutHints::from_vec(&ffi::view_layout_hints(&*v))).flatten()
    }
    pub fn set_layout_hints(&self, hints: LayoutHints) {
        self.with(|v| ffi::view_set_layout_hints(v, &hints.to_vec()));
    }
    /// The size the view would like, before the parent's hints.
    pub fn size_hint(&self) -> Size {
        self.with(|v| sz(ffi::view_size_hint(&*v))).unwrap_or_default()
    }
    pub fn layout_height_for_width(&self, width: f64) -> f64 {
        self.with(|v| ffi::view_height_for_width(&*v, width)).unwrap_or(0.0)
    }
    /// The size hint with the layout hints applied.
    pub fn measured_size(&self) -> Size {
        self.with(|v| sz(ffi::view_preferred_size(&*v))).unwrap_or_default()
    }
    pub fn request_layout(&self) {
        self.with(|v| ffi::view_request_layout(v));
    }
    pub fn request_paint(&self) {
        self.with(|v| ffi::view_request_paint(v));
    }
    pub fn request_paint_rect(&self, rect: Rect) {
        self.with(|v| ffi::view_request_paint_rect(v, rect.x, rect.y, rect.width, rect.height));
    }
    pub fn measurement_generation(&self) -> u64 {
        self.with(|v| ffi::view_measurement_generation(&*v)).unwrap_or(0)
    }
    pub fn map_from_window(&self, point: Point) -> Point {
        self.with(|v| pt(ffi::view_map_from_window(&*v, point.x, point.y))).unwrap_or(point)
    }
    pub fn map_to_window(&self, point: Point) -> Point {
        self.with(|v| pt(ffi::view_map_to_window(&*v, point.x, point.y))).unwrap_or(point)
    }
    pub fn set_tracks_hover(&self, tracks: bool) {
        self.with(|v| ffi::view_set_tracks_hover(v, tracks));
    }
    pub fn tracks_hover(&self) -> bool {
        self.with(|v| ffi::view_tracks_hover(&*v)).unwrap_or(false)
    }
    pub fn is_hovered(&self) -> bool {
        self.with(|v| ffi::view_is_hovered(&*v)).unwrap_or(false)
    }
}

// ---------------------------------------------------------------------------------------------
// Layouts
// ---------------------------------------------------------------------------------------------

impl_handle!([Column, Row] {
    pub fn box_spacing(&self) -> f64 {
        self.with(|v| ffi::box_spacing(&*v)).unwrap_or(0.0)
    }
    pub fn box_margins(&self) -> Margins {
        self.with(|v| mg(ffi::box_margins(&*v))).unwrap_or_default()
    }
    pub fn is_vertical(&self) -> bool {
        self.with(|v| ffi::box_is_vertical(&*v)).unwrap_or(false)
    }
    /// A gap that takes `stretch` shares of the leftover space.
    pub fn add_stretch(&self, stretch: f64) -> Option<Handle<AnyView>> {
        let ptr = self.with(|v| unsafe { ffi::box_add_stretch(v, stretch) })?;
        crate::handle_for(ptr, &self.alive)
    }
});

impl Handle<Grid> {
    pub fn set_columns(&self, columns: i32) {
        self.with(|v| ffi::grid_set_columns(v, columns));
    }
    pub fn columns(&self) -> i32 {
        self.with(|v| ffi::grid_columns(&*v)).unwrap_or(0)
    }
    pub fn set_column_spacing(&self, spacing: f64) {
        self.with(|v| ffi::grid_set_column_spacing(v, spacing));
    }
    pub fn set_row_spacing(&self, spacing: f64) {
        self.with(|v| ffi::grid_set_row_spacing(v, spacing));
    }
    pub fn set_grid_margins(&self, margins: Margins) {
        self.with(|v| ffi::grid_set_margins(v, margins.left, margins.top, margins.right, margins.bottom));
    }
}

impl_handle!([RowLayout, ColumnLayout, GridLayout] {
    pub fn set_cell_spacing(&self, spacing: f64) {
        self.with(|v| ffi::cell_set_spacing(v, spacing));
    }
    pub fn set_cell_row_spacing(&self, spacing: f64) {
        self.with(|v| ffi::cell_set_row_spacing(v, spacing));
    }
    pub fn set_cell_column_spacing(&self, spacing: f64) {
        self.with(|v| ffi::cell_set_column_spacing(v, spacing));
    }
    pub fn set_padding(&self, padding: Margins) {
        self.with(|v| ffi::cell_set_padding(v, padding.left, padding.top, padding.right, padding.bottom));
    }
    pub fn padding(&self) -> Margins {
        self.with(|v| mg(ffi::cell_padding(&*v))).unwrap_or_default()
    }
    pub fn horizontal_extent(&self) -> Extent {
        self.with(|v| extent(ffi::cell_horizontal_extent(&*v))).unwrap_or_default()
    }
    pub fn vertical_extent(&self, width: f64) -> Extent {
        self.with(|v| extent(ffi::cell_vertical_extent(&*v, width))).unwrap_or_default()
    }
});

impl Handle<GridLayout> {
    pub fn set_cell_columns(&self, columns: i32) {
        self.with(|v| ffi::cell_set_columns(v, columns));
    }
}

// ---------------------------------------------------------------------------------------------
// Scrolling
// ---------------------------------------------------------------------------------------------

impl Handle<ScrollView> {
    /// Replaces the scrolled content. The old content (and its handles) is gone.
    pub fn set_content<C>(&self, content: Root<C>) -> Handle<C> {
        crate::replace_slot(self, "content", content.alive());
        let handle = (*content).clone();
        let view = content.adopt(&self.alive);
        self.with(|v| ffi::scroll_set_content(v, view));
        handle
    }
    pub fn content(&self) -> Option<Handle<AnyView>> {
        let ptr = self.with(|v| unsafe { ffi::scroll_content(v) })?;
        crate::handle_for(ptr, &self.alive)
    }
}

impl_handle!([ScrollView, ListView, ZoomView] {
    pub fn set_scroll_directions(&self, horizontal: bool, vertical: bool) {
        self.with(|v| ffi::scroll_set_directions(v, horizontal, vertical));
    }
    pub fn set_elastic(&self, elastic: bool) {
        self.with(|v| ffi::scroll_set_elastic(v, elastic));
    }
    pub fn set_paged(&self, paged: bool) {
        self.with(|v| ffi::scroll_set_paged(v, paged));
    }
    pub fn set_vertical_bar_padding(&self, top: f64, bottom: f64) {
        self.with(|v| ffi::scroll_set_vertical_bar_padding(v, top, bottom));
    }
    pub fn set_corner_radius(&self, radius: f64) {
        self.with(|v| ffi::scroll_set_corner_radius(v, radius));
    }
    pub fn set_bottom_corner_radius(&self, radius: f64) {
        self.with(|v| ffi::scroll_set_bottom_corner_radius(v, radius));
    }
    pub fn set_bars_below_content(&self, below: bool) {
        self.with(|v| ffi::scroll_set_bars_below_content(v, below));
    }
    pub fn set_vertical_bar_policy(&self, policy: BarPolicy) {
        self.with(|v| ffi::scroll_set_vertical_bar_policy(v, policy as i32));
    }
    pub fn scroll_position(&self) -> Point {
        self.with(|v| pt(ffi::scroll_position(&*v))).unwrap_or_default()
    }
    pub fn set_scroll_position(&self, position: Point) {
        self.with(|v| ffi::scroll_set_position(v, position.x, position.y));
    }
    pub fn ensure_visible(&self, rect: Rect) {
        self.with(|v| ffi::scroll_ensure_visible(v, rect.x, rect.y, rect.width, rect.height));
    }
    pub fn content_size(&self) -> Size {
        self.with(|v| sz(ffi::scroll_content_size(&*v))).unwrap_or_default()
    }
    pub fn on_scrolled(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::scroll_on_scrolled(v, unit(f)));
    }
});

impl Handle<ListView> {
    /// Rows are made by `create` when needed, bound to a row index by `bind`, and reused as the
    /// list scrolls, so `bind` must set every property that depends on the row. The rows live as
    /// long as the list.
    pub fn set_rows<C: 'static>(
        &self,
        mut create: impl FnMut() -> Root<C> + 'static,
        mut bind: impl FnMut(&Handle<C>, usize) + 'static,
    ) {
        let owner = self.alive.clone();
        let owner2 = self.alive.clone();
        let create = FactoryCb(Box::new(move || create().adopt(&owner)));
        let bind = BindCb(Box::new(move |ptr, row| {
            if let Some(handle) = crate::handle_for::<C>(ptr, &owner2) {
                bind(&handle, row);
            }
        }));
        self.with(|v| ffi::list_set_factory(v, Box::new(create), Box::new(bind)));
    }
    pub fn set_row_count(&self, count: usize) {
        self.with(|v| ffi::list_set_row_count(v, count));
    }
    pub fn row_count(&self) -> usize {
        self.with(|v| ffi::list_row_count(&*v)).unwrap_or(0)
    }
    pub fn set_row_height(&self, height: f64) {
        self.with(|v| ffi::list_set_row_height(v, height));
    }
    pub fn row_height(&self) -> f64 {
        self.with(|v| ffi::list_row_height(&*v)).unwrap_or(0.0)
    }
    pub fn set_row_spacing(&self, spacing: f64) {
        self.with(|v| ffi::list_set_spacing(v, spacing));
    }
    pub fn set_list_margins(&self, margins: Margins) {
        self.with(|v| ffi::list_set_margins(v, margins.left, margins.top, margins.right, margins.bottom));
    }
    /// Binds every visible row again.
    pub fn reload(&self) {
        self.with(|v| ffi::list_reload(v));
    }
    /// The view showing `row` now, if it is on screen. `C` must be what the rows were made as.
    pub fn row_view<C>(&self, row: usize) -> Option<Handle<C>> {
        let ptr = self.with(|v| unsafe { ffi::list_item_for_row(v, row) })?;
        crate::handle_for(ptr, &self.alive)
    }
    pub fn row_rect(&self, row: usize) -> Rect {
        self.with(|v| rc(ffi::list_row_rect(&*v, row))).unwrap_or_default()
    }
    pub fn scroll_to_row(&self, row: usize) {
        self.with(|v| ffi::list_scroll_to_row(v, row));
    }
}

impl Handle<HeaderBackdrop> {
    pub fn set_separator_visible(&self, visible: bool) {
        self.with(|v| ffi::backdrop_set_separator_visible(v, visible));
    }
    pub fn set_base_color(&self, color: Option<crate::Color>) {
        self.with(|v| ffi::backdrop_set_base_color(v, color.is_some(), color.map_or(0, |c| c.argb())));
    }
    pub fn set_tint_color(&self, color: Option<crate::Color>) {
        self.with(|v| ffi::backdrop_set_tint_color(v, color.is_some(), color.map_or(0, |c| c.argb())));
    }
}

impl Handle<SidebarDivider> {
    pub fn minimum_width(&self) -> f64 {
        self.with(|v| ffi::divider_minimum_width(&*v)).unwrap_or(0.0)
    }
    pub fn maximum_width(&self) -> f64 {
        self.with(|v| ffi::divider_maximum_width(&*v)).unwrap_or(0.0)
    }
    pub fn default_width(&self) -> f64 {
        self.with(|v| ffi::divider_default_width(&*v)).unwrap_or(0.0)
    }
    pub fn set_sidebar_width(&self, width: f64) {
        self.with(|v| ffi::divider_set_sidebar_width(v, width));
    }
    pub fn sidebar_width(&self) -> f64 {
        self.with(|v| ffi::divider_sidebar_width(&*v)).unwrap_or(0.0)
    }
    /// While the user drags.
    pub fn on_resized(&self, f: impl FnMut(f64) + 'static) {
        self.with(|v| ffi::divider_on_resized(v, f64cb(f)));
    }
    /// When the drag ends.
    pub fn on_finished(&self, f: impl FnMut(f64) + 'static) {
        self.with(|v| ffi::divider_on_finished(v, f64cb(f)));
    }
}

// ---------------------------------------------------------------------------------------------
// Tabs and header
// ---------------------------------------------------------------------------------------------

impl Handle<TabBar> {
    pub fn count(&self) -> i32 {
        self.with(|v| ffi::tabs_count(&*v)).unwrap_or(0)
    }
    pub fn insert_tab(&self, index: i32, title: &str) {
        self.with(|v| ffi::tabs_insert(v, index, title));
    }
    pub fn remove_tab(&self, index: i32) {
        self.with(|v| ffi::tabs_remove(v, index));
    }
    pub fn move_tab(&self, from: i32, to: i32) {
        self.with(|v| ffi::tabs_move(v, from, to));
    }
    pub fn set_tab_title(&self, index: i32, title: &str) {
        self.with(|v| ffi::tabs_set_title(v, index, title));
    }
    pub fn tab_title(&self, index: i32) -> String {
        self.with(|v| ffi::tabs_title(&*v, index)).unwrap_or_default()
    }
    pub fn set_tab_modified(&self, index: i32, modified: bool) {
        self.with(|v| ffi::tabs_set_modified(v, index, modified));
    }
    pub fn current_index(&self) -> i32 {
        self.with(|v| ffi::tabs_current(&*v)).unwrap_or(-1)
    }
    pub fn set_current_index(&self, index: i32) {
        self.with(|v| ffi::tabs_set_current(v, index));
    }
    /// `None` follows the system.
    pub fn set_dark_mode(&self, dark: Option<bool>) {
        self.with(|v| ffi::tabs_set_dark_mode(v, dark.map_or(-1, |d| d as i32)));
    }
    pub fn set_text_color(&self, color: Option<crate::Color>) {
        self.with(|v| ffi::tabs_set_text_color(v, color.is_some(), color.map_or(0, |c| c.argb())));
    }
    pub fn set_tab_width_range(&self, minimum: f64, maximum: f64) {
        self.with(|v| ffi::tabs_set_tab_width_range(v, minimum, maximum));
    }
    pub fn set_track_insets(&self, insets: Margins) {
        self.with(|v| ffi::tabs_set_track_insets(v, insets.left, insets.top, insets.right, insets.bottom));
    }
    pub fn set_pressed_feedback(&self, pressed: bool) {
        self.with(|v| ffi::tabs_set_pressed_feedback(v, pressed));
    }
    pub fn set_lone_tab_draggable(&self, draggable: bool) {
        self.with(|v| ffi::tabs_set_lone_tab_draggable(v, draggable));
    }
    pub fn set_spring_load_index(&self, index: i32) {
        self.with(|v| ffi::tabs_set_spring_load_index(v, index));
    }
    pub fn track_width(&self) -> f64 {
        self.with(|v| ffi::tabs_track_width(&*v)).unwrap_or(0.0)
    }
    pub fn tab_rect(&self, index: i32) -> Rect {
        self.with(|v| rc(ffi::tabs_tab_rect(&*v, index))).unwrap_or_default()
    }
    pub fn index_at(&self, position: Point) -> i32 {
        self.with(|v| ffi::tabs_index_at(&*v, position.x, position.y)).unwrap_or(-1)
    }
    pub fn start_rename(&self, index: i32) {
        self.with(|v| ffi::tabs_start_rename(v, index));
    }
    /// A tab dragged in from another window: show it at `x`.
    pub fn begin_incoming(&self, title: &str, x: f64) {
        self.with(|v| ffi::tabs_begin_incoming(v, title, x));
    }
    pub fn set_incoming_x(&self, x: f64) {
        self.with(|v| ffi::tabs_set_incoming_x(v, x));
    }
    pub fn end_incoming(&self, dropped: bool) {
        self.with(|v| ffi::tabs_end_incoming(v, dropped));
    }
    pub fn incoming_index(&self) -> i32 {
        self.with(|v| ffi::tabs_incoming_index(&*v)).unwrap_or(-1)
    }
    pub fn cancel_detach(&self) {
        self.with(|v| ffi::tabs_cancel_detach(v));
    }
    pub fn on_current_changed(&self, f: impl FnMut(i32) + 'static) {
        self.with(|v| ffi::tabs_on_current_changed(v, intcb(f)));
    }
    pub fn on_close_requested(&self, f: impl FnMut(i32) + 'static) {
        self.with(|v| ffi::tabs_on_close_requested(v, intcb(f)));
    }
    pub fn on_move_requested(&self, f: impl FnMut(i32, i32) + 'static) {
        self.with(|v| ffi::tabs_on_move_requested(v, Box::new(IntIntCb(Box::new(f)))));
    }
    /// A tab was dragged out of the bar; the point is in window coordinates.
    pub fn on_detach_requested(&self, f: impl FnMut(i32, Point) + 'static) {
        self.with(|v| ffi::tabs_on_detach_requested(v, Box::new(IntPointCb(Box::new(f)))));
    }
    pub fn on_rename_requested(&self, f: impl FnMut(i32, &str) + 'static) {
        self.with(|v| ffi::tabs_on_rename_requested(v, Box::new(IntStrCb(Box::new(f)))));
    }
    pub fn on_context_menu_requested(&self, f: impl FnMut(i32, Point) + 'static) {
        self.with(|v| ffi::tabs_on_context_menu_requested(v, Box::new(IntPointCb(Box::new(f)))));
    }
}

impl Handle<WindowHeader> {
    /// Replaces the header's content; the old content (and its handles) is gone.
    pub fn set_content<C>(&self, content: Root<C>) -> Handle<C> {
        crate::replace_slot(self, "content", content.alive());
        let handle = (*content).clone();
        let view = content.adopt(&self.alive);
        self.with(|v| ffi::header_set_content(v, view));
        handle
    }
    pub fn content(&self) -> Option<Handle<AnyView>> {
        let ptr = self.with(|v| unsafe { ffi::header_content(v) })?;
        crate::handle_for(ptr, &self.alive)
    }
    pub fn set_minimize_visible(&self, visible: bool) {
        self.with(|v| ffi::header_set_minimize_visible(v, visible));
    }
    pub fn set_maximize_visible(&self, visible: bool) {
        self.with(|v| ffi::header_set_maximize_visible(v, visible));
    }
    pub fn set_minimize_enabled(&self, enabled: bool) {
        self.with(|v| ffi::header_set_minimize_enabled(v, enabled));
    }
    pub fn set_maximize_enabled(&self, enabled: bool) {
        self.with(|v| ffi::header_set_maximize_enabled(v, enabled));
    }
    pub fn set_close_visible(&self, visible: bool) {
        self.with(|v| ffi::header_set_close_visible(v, visible));
    }
    pub fn toggle_maximized(&self) {
        self.with(|v| ffi::header_toggle_maximized(v));
    }
    pub fn set_close_only(&self, close_only: bool) {
        self.with(|v| ffi::header_set_close_only(v, close_only));
    }
    pub fn set_button_margin(&self, margin: f64) {
        self.with(|v| ffi::header_set_button_margin(v, margin));
    }
    pub fn set_buttons_centered(&self, centered: bool) {
        self.with(|v| ffi::header_set_buttons_centered(v, centered));
    }
    pub fn set_button_size(&self, size: f64) {
        self.with(|v| ffi::header_set_button_size(v, size));
    }
    pub fn set_content_under_buttons(&self, under: bool) {
        self.with(|v| ffi::header_set_content_under_buttons(v, under));
    }
    pub fn leading_inset(&self) -> f64 {
        self.with(|v| ffi::header_leading_inset(&*v)).unwrap_or(0.0)
    }
    pub fn buttons_top(&self) -> f64 {
        self.with(|v| ffi::header_buttons_top(&*v)).unwrap_or(0.0)
    }
}

// ---------------------------------------------------------------------------------------------
// Images
// ---------------------------------------------------------------------------------------------

impl Handle<ImageView> {
    pub fn set_source(&self, path: &str) {
        self.with(|v| ffi::image_set_source(v, path));
    }
    pub fn source(&self) -> String {
        self.with(|v| ffi::image_source(&*v)).unwrap_or_default()
    }
    /// Decode a small version only.
    pub fn set_thumbnail(&self, thumbnail: bool) {
        self.with(|v| ffi::image_set_thumbnail(v, thumbnail));
    }
    /// Shows raw `0xAARRGGBB` pixels, `stride` pixels per row. Ignored when `pixels` is too
    /// short for the size.
    pub fn set_pixels(&self, width: i32, height: i32, pixels: &[u32], stride: usize, premultiplied: bool, device_pixel_ratio: f64) {
        self.with(|v| ffi::image_set_pixels(v, width, height, pixels, stride, premultiplied, device_pixel_ratio));
    }
    pub fn set_fill_mode(&self, mode: FillMode) {
        self.with(|v| ffi::image_set_fill_mode(v, mode as i32));
    }
    pub fn fill_mode(&self) -> FillMode {
        self.with(|v| FillMode::from_i32(ffi::image_fill_mode(&*v))).unwrap_or(FillMode::Stretch)
    }
    pub fn set_source_size(&self, size: Size) {
        self.with(|v| ffi::image_set_source_size(v, size.width, size.height));
    }
    /// Honour the file's orientation tag.
    pub fn set_auto_transform(&self, auto: bool) {
        self.with(|v| ffi::image_set_auto_transform(v, auto));
    }
    pub fn set_corner_radius(&self, radius: f64, continuous: bool) {
        self.with(|v| ffi::image_set_corner_radius(v, radius, continuous));
    }
    pub fn set_smooth(&self, smooth: bool) {
        self.with(|v| ffi::image_set_smooth(v, smooth));
    }
    pub fn set_mipmap(&self, mipmap: bool) {
        self.with(|v| ffi::image_set_mipmap(v, mipmap));
    }
    pub fn set_quarter_turns(&self, turns: i32) {
        self.with(|v| ffi::image_set_quarter_turns(v, turns));
    }
    pub fn set_rendering(&self, rendering: ImageRendering) {
        self.with(|v| ffi::image_set_rendering(v, rendering as i32));
    }
    pub fn status(&self) -> ImageStatus {
        self.with(|v| ImageStatus::from_i32(ffi::image_status(&*v))).unwrap_or(ImageStatus::Null)
    }
    pub fn on_status_changed(&self, mut f: impl FnMut(ImageStatus) + 'static) {
        self.with(|v| ffi::image_on_status_changed(v, intcb(move |s| f(ImageStatus::from_i32(s)))));
    }
}

impl Handle<IconImage> {
    pub fn set_icon_name(&self, name: &str) {
        self.with(|v| ffi::icon_set_name(v, name));
    }
    pub fn icon_name(&self) -> String {
        self.with(|v| ffi::icon_name(&*v)).unwrap_or_default()
    }
    pub fn set_pixels(&self, pixels: i32) {
        self.with(|v| ffi::icon_set_pixels(v, pixels));
    }
    pub fn set_fallback_name(&self, name: &str) {
        self.with(|v| ffi::icon_set_fallback_name(v, name));
    }
}

impl IconImage {
    /// Loads an icon into the cache ahead of use; `false` when it is not found.
    pub fn preload(name: &str, pixels: i32) -> bool {
        ffi::icon_preload(name, pixels)
    }
}

/// What the file header says about an image.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImageInfo {
    pub readable: bool,
    pub width: i32,
    pub height: i32,
    pub animated: bool,
    pub vector: bool,
}

impl Handle<ZoomView> {
    /// `prepared` is the size the image was prepared at, `ratio` its device pixel ratio.
    pub fn set_image(&self, path: &str, info: ImageInfo, prepared: Size, ratio: f64) {
        self.with(|v| {
            ffi::zoom_set_image(
                v, path, info.readable, info.width, info.height, info.animated, info.vector,
                prepared.width, prepared.height, ratio,
            )
        });
    }
    pub fn is_loading(&self) -> bool {
        self.with(|v| ffi::zoom_is_loading(&*v)).unwrap_or(false)
    }
    pub fn has_failed(&self) -> bool {
        self.with(|v| ffi::zoom_has_failed(&*v)).unwrap_or(false)
    }
    pub fn is_zoomed(&self) -> bool {
        self.with(|v| ffi::zoom_is_zoomed(&*v)).unwrap_or(false)
    }
    pub fn zoom(&self) -> f64 {
        self.with(|v| ffi::zoom_zoom(&*v)).unwrap_or(1.0)
    }
    pub fn image_point(&self, at: Point) -> Point {
        self.with(|v| pt(ffi::zoom_image_point(&*v, at.x, at.y))).unwrap_or(at)
    }
    pub fn set_quarter_turns(&self, turns: i32) {
        self.with(|v| ffi::zoom_set_quarter_turns(v, turns));
    }
    pub fn quarter_turns(&self) -> i32 {
        self.with(|v| ffi::zoom_quarter_turns(&*v)).unwrap_or(0)
    }
    pub fn set_zoom_and_position(&self, zoom: f64, position: Point) {
        self.with(|v| ffi::zoom_set_zoom_and_position(v, zoom, position.x, position.y));
    }
    pub fn zoom_by(&self, factor: f64, at: Point, animate: bool) {
        self.with(|v| ffi::zoom_zoom_by(v, factor, at.x, at.y, animate));
    }
    pub fn zoom_to(&self, target: f64, at: Point, animate: bool) {
        self.with(|v| ffi::zoom_zoom_to(v, target, at.x, at.y, animate));
    }
    pub fn zoom_to_fit(&self) {
        self.with(|v| ffi::zoom_zoom_to_fit(v));
    }
    pub fn zoom_to_actual_size(&self) {
        self.with(|v| ffi::zoom_zoom_to_actual_size(v));
    }
    pub fn center(&self) -> Point {
        self.with(|v| pt(ffi::zoom_center(&*v))).unwrap_or_default()
    }
    pub fn set_top_inset(&self, inset: f64) {
        self.with(|v| ffi::zoom_set_top_inset(v, inset));
    }
    pub fn top_inset(&self) -> f64 {
        self.with(|v| ffi::zoom_top_inset(&*v)).unwrap_or(0.0)
    }
    pub fn on_status_changed(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::zoom_on_status_changed(v, unit(f)));
    }
    /// The point is in window coordinates.
    pub fn on_context_menu_requested(&self, f: impl FnMut(Point) + 'static) {
        self.with(|v| ffi::zoom_on_context_menu_requested(v, Box::new(PointCb(Box::new(f)))));
    }
}
