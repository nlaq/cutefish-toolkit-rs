//! Menu popups, popup windows, the drop-down popup, the clipboard, drag and drop, the file drop
//! area and GPU subsurfaces.

use std::pin::Pin;

use cxx::UniquePtr;

use crate::{Alive, AliveNode, AnyView, Container, Handle, Menu, MenuItem, Point, PopupPlacement, Rect, Root, Size, Window};

#[cxx::bridge(namespace = "cutefish_rs_popups")]
mod ffi {
    struct MimeEntry {
        mime: String,
        data: Vec<u8>,
    }

    extern "Rust" {
        type UnitCb;
        type IntCb;
        type IntIntCb;
        type IntBoolCb;
        type StrCb;
        type UrlPred;
        type StrListCb;
        type DragDataCb;
        type DataCb;
        fn call_unit(cb: &mut UnitCb);
        fn call_int(cb: &mut IntCb, v: i32);
        fn call_int_int(cb: &mut IntIntCb, a: i32, b: i32);
        fn call_int_bool(cb: &mut IntBoolCb, a: i32, b: bool);
        fn call_str(cb: &mut StrCb, s: &str);
        fn call_str_pred(cb: &mut UrlPred, s: &str) -> bool;
        fn call_str_list(cb: &mut StrListCb, v: Vec<String>);
        fn call_drag_data(cb: &mut DragDataCb, mime: &str) -> Vec<u8>;
        fn call_data(cb: &mut DataCb, has: bool, data: Vec<u8>);
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/popups_shim.h");

        #[namespace = "cutefish::ui"]
        type View = crate::ffi::View;
        #[namespace = "cutefish::ui"]
        type Window = crate::ffi::Window;
        #[namespace = "cutefish::ui"]
        type Menu = crate::ffi::Menu;
        #[namespace = "cutefish::ui"]
        type Bitmap = crate::images::ffi::Bitmap;
        #[namespace = "cutefish::ui"]
        type DropDownPopup;
        #[namespace = "cutefish::ui"]
        type Subsurface;

        fn menu_popup(view: Pin<&mut Menu>, window: Pin<&mut Window>, x: f64, y: f64);
        fn menu_popup_at(view: Pin<&mut Menu>, window: Pin<&mut Window>, x: f64, y: f64);
        fn menu_popup_for(view: Pin<&mut Menu>, view2: Pin<&mut View>, gap: f64, has_rect: bool, x: f64, y: f64, w: f64, h: f64, from_keyboard: bool);
        fn menu_close(view: Pin<&mut Menu>);
        fn menu_is_open(view: &Menu) -> bool;
        fn menu_clear(view: Pin<&mut Menu>);
        fn menu_items_changed(view: Pin<&mut Menu>);
        fn menu_set_item_text(view: Pin<&mut Menu>, index: usize, a2: &str);
        fn menu_set_item_visible(view: Pin<&mut Menu>, index: usize, a2: bool);
        fn menu_set_item_state(view: Pin<&mut Menu>, index: usize, state: i32);
        fn menu_set_item_shortcut(view: Pin<&mut Menu>, index: usize, a2: &str);
        fn menu_set_item_icon(view: Pin<&mut Menu>, index: usize, a2: &str);
        fn menu_set_item_glyph(view: Pin<&mut Menu>, index: usize, a2: &str);
        fn menu_set_item_font_family(view: Pin<&mut Menu>, index: usize, a2: &str);
        fn menu_set_item_maximum_width(view: Pin<&mut Menu>, index: usize, a2: f64);
        fn menu_set_minimum_width(view: Pin<&mut Menu>, a1: f64);
        fn menu_set_drop_down(view: Pin<&mut Menu>, a1: bool);
        fn menu_set_arrow(view: Pin<&mut Menu>, edge: i32, x: f64, y: f64);
        fn menu_set_arrow_size(view: Pin<&mut Menu>, width: f64, length: f64);
        fn menu_set_continuous_corners(view: Pin<&mut Menu>, a1: bool);
        fn menu_set_available_geometry(view: Pin<&mut Menu>, has: bool, x: f64, y: f64, w: f64, h: f64);
        fn menu_implicit_size(view: Pin<&mut Menu>, a1: Pin<&mut Window>) -> Vec<f64>;
        fn menu_minimum_edge_length(view: &Menu) -> f64;
        fn menu_on_closed(view: Pin<&mut Menu>, a1: Box<UnitCb>);
        fn menu_on_about_to_show(view: Pin<&mut Menu>, a1: Box<UnitCb>);
        fn menu_on_navigate_left(view: Pin<&mut Menu>, a1: Box<UnitCb>);
        fn menu_on_navigate_right(view: Pin<&mut Menu>, a1: Box<UnitCb>);
        fn popup_window_new(parent: Pin<&mut Window>, placement: &[f64], grab: bool) -> UniquePtr<Window>;
        fn window_set_popup_placement(view: Pin<&mut Window>, placement: &[f64]);
        fn window_is_popup(view: &Window) -> bool;
        fn make_drop_down_popup() -> UniquePtr<DropDownPopup>;
        fn drop_down_set_content(view: Pin<&mut DropDownPopup>, content: UniquePtr<View>);
        unsafe fn drop_down_content(view: Pin<&mut DropDownPopup>) -> *mut View;
        fn drop_down_popup_for(view: Pin<&mut DropDownPopup>, view2: Pin<&mut View>, gap: f64, has_rect: bool, x: f64, y: f64, w: f64, h: f64);
        fn drop_down_close(view: Pin<&mut DropDownPopup>);
        fn drop_down_is_open(view: &DropDownPopup) -> bool;
        fn drop_down_update_size(view: Pin<&mut DropDownPopup>);
        fn drop_down_on_closed(view: Pin<&mut DropDownPopup>, a1: Box<UnitCb>);
        fn clipboard_set_text(text: &str, mode: i32);
        fn clipboard_request_text(mode: i32, callback: Box<StrCb>);
        fn clipboard_set_mime_data(entries: Vec<MimeEntry>, mode: i32);
        fn clipboard_clear(mode: i32);
        fn clipboard_mime_types(mode: i32) -> Vec<String>;
        fn clipboard_has_text(mode: i32) -> bool;
        fn clipboard_request_data(mime_type: &str, mode: i32, callback: Box<DataCb>);
        fn clipboard_owns_data(mode: i32) -> bool;
        fn clipboard_supports_selection() -> bool;
        fn clipboard_on_changed(callback: Box<IntCb>);
        fn view_start_drag(view: Pin<&mut View>, mime_types: Vec<String>, data: Box<DragDataCb>, actions: u32, hot_x: f64, hot_y: f64, icon: UniquePtr<Bitmap>, icon_scale: f64, has_finished: bool, on_finished: Box<IntCb>, has_ended: bool, on_ended: Box<IntBoolCb>) -> bool;
        fn make_file_drop_area() -> UniquePtr<View>;
        fn drop_area_set_filter(view: Pin<&mut View>, a1: Box<UrlPred>);
        fn drop_area_on_dropped(view: Pin<&mut View>, a1: Box<StrListCb>);
        fn drop_area_on_contains_drag_changed(view: Pin<&mut View>, a1: Box<UnitCb>);
        fn drop_area_set_action(view: Pin<&mut View>, action: u32);
        fn drop_area_contains_drag(view: &View) -> bool;
        fn make_subsurface(view: Pin<&mut Window>, stacking: i32) -> UniquePtr<Subsurface>;
        fn subsurface_is_valid(view: &Subsurface) -> bool;
        fn subsurface_set_geometry(view: Pin<&mut Subsurface>, x: f64, y: f64, w: f64, h: f64);
        fn subsurface_geometry(view: &Subsurface) -> Vec<f64>;
        fn subsurface_set_opaque(view: Pin<&mut Subsurface>, a1: bool);
        fn subsurface_set_stacking(view: Pin<&mut Subsurface>, a1: i32);
        fn subsurface_set_buffer_scale(view: Pin<&mut Subsurface>, a1: f64);
        fn subsurface_on_resize(view: Pin<&mut Subsurface>, a1: Box<IntIntCb>);
        fn subsurface_set_resize_timeout(view: Pin<&mut Subsurface>, ms: i32);
        fn subsurface_get_proc_address(name: &str) -> usize;
        fn subsurface_egl_display(view: &Subsurface) -> usize;
        fn subsurface_wayland_display() -> usize;
        fn subsurface_make_current(view: Pin<&mut Subsurface>) -> bool;
        fn subsurface_make_current_with(view: Pin<&mut Subsurface>, egl_context: usize) -> bool;
        fn subsurface_done_current(view: Pin<&mut Subsurface>);
        fn subsurface_begin_frame(view: Pin<&mut Subsurface>) -> Vec<i32>;
        fn subsurface_begin_frame_with(view: Pin<&mut Subsurface>, egl_context: usize) -> Vec<i32>;
        fn subsurface_end_frame(view: Pin<&mut Subsurface>) -> bool;
        fn subsurface_wait_for_frame(view: Pin<&mut Subsurface>, timeout_ms: i32) -> bool;
        fn subsurface_wake_up(view: Pin<&mut Subsurface>);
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
pub(crate) struct IntCb(Box<dyn FnMut(i32)>);
pub(crate) struct IntIntCb(Box<dyn FnMut(i32, i32)>);
pub(crate) struct IntBoolCb(Box<dyn FnMut(i32, bool)>);
pub(crate) struct StrCb(Box<dyn FnMut(&str)>);
pub(crate) struct UrlPred(Box<dyn FnMut(&str) -> bool>);
pub(crate) struct StrListCb(Box<dyn FnMut(Vec<String>)>);
pub(crate) struct DragDataCb(Box<dyn FnMut(&str) -> Vec<u8>>);
pub(crate) struct DataCb(Box<dyn FnMut(Option<Vec<u8>>)>);

fn call_unit(cb: &mut UnitCb) {
    guard(|| (cb.0)())
}
fn call_int(cb: &mut IntCb, v: i32) {
    guard(|| (cb.0)(v))
}
fn call_int_int(cb: &mut IntIntCb, a: i32, b: i32) {
    guard(|| (cb.0)(a, b))
}
fn call_int_bool(cb: &mut IntBoolCb, a: i32, b: bool) {
    guard(|| (cb.0)(a, b))
}
fn call_str(cb: &mut StrCb, s: &str) {
    guard(|| (cb.0)(s))
}
fn call_str_pred(cb: &mut UrlPred, s: &str) -> bool {
    guard(|| (cb.0)(s))
}
fn call_str_list(cb: &mut StrListCb, v: Vec<String>) {
    guard(|| (cb.0)(v))
}
fn call_drag_data(cb: &mut DragDataCb, mime: &str) -> Vec<u8> {
    guard(|| (cb.0)(mime))
}
fn call_data(cb: &mut DataCb, has: bool, data: Vec<u8>) {
    guard(|| (cb.0)(has.then_some(data)))
}

fn unit(f: impl FnMut() + 'static) -> Box<UnitCb> {
    Box::new(UnitCb(Box::new(f)))
}
fn size_of(v: Vec<f64>) -> Size {
    Size::new(v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0))
}
fn rect_of(v: Vec<f64>) -> Rect {
    let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
    Rect::new(g(0), g(1), g(2), g(3))
}
fn rect_args(r: Option<Rect>) -> (bool, f64, f64, f64, f64) {
    match r {
        Some(r) => (true, r.x, r.y, r.width, r.height),
        None => (false, 0.0, 0.0, 0.0, 0.0),
    }
}

impl PopupPlacement {
    fn to_vec(self) -> Vec<f64> {
        vec![
            self.anchor_rect.x,
            self.anchor_rect.y,
            self.anchor_rect.width,
            self.anchor_rect.height,
            self.anchor as i32 as f64,
            self.gravity as i32 as f64,
            self.offset.x,
            self.offset.y,
            self.flip_x as i32 as f64,
            self.flip_y as i32 as f64,
            self.slide as i32 as f64,
            self.resize as i32 as f64,
        ]
    }
}

impl Default for PopupPlacement {
    /// The toolkit's defaults: below-left of the anchor, flipping and sliding to fit.
    fn default() -> Self {
        PopupPlacement {
            anchor_rect: Rect::default(),
            anchor: crate::PopupAnchor::BottomLeft,
            gravity: crate::PopupAnchor::BottomRight,
            offset: Point::default(),
            flip_x: true,
            flip_y: true,
            slide: true,
            resize: false,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Menu popups
// ---------------------------------------------------------------------------------------------

/// Check state of a menu row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItemState {
    Off = 0,
    On = 1,
    Mixed = 2,
}

/// The side of a popup menu its arrow points out of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowEdge {
    None = 0,
    Top = 1,
    Bottom = 2,
    Left = 3,
    Right = 4,
}

impl Menu {
    /// Adds more rows to the menu.
    pub fn edit(&mut self, f: impl FnOnce(&mut crate::MenuBuilder<'_>)) {
        let ptr = self.ptr();
        f(&mut crate::MenuBuilder { ptr, _menu: std::marker::PhantomData });
    }
    /// Opens the menu at a point of `window`, placed by the compositor (flipped to fit).
    pub fn popup(&mut self, window: &mut Window, position: Point) {
        ffi::menu_popup(self.menu.pin_mut(), window.win(), position.x, position.y);
    }
    /// Opens the menu with its top left corner at `top_left`, moved to fit in the screen.
    pub fn popup_at(&mut self, window: &mut Window, top_left: Point) {
        ffi::menu_popup_at(self.menu.pin_mut(), window.win(), top_left.x, top_left.y);
    }
    /// Opens the menu under `view`, or under `rect` of it (view coordinates). `gap` is the space
    /// kept between the two. Does nothing when the view is not in a window.
    pub fn popup_for<K>(&mut self, view: &Handle<K>, gap: f64, rect: Option<Rect>, from_keyboard: bool) {
        let (has, x, y, w, h) = rect_args(rect);
        let menu = self.menu.pin_mut();
        view.with(|v| ffi::menu_popup_for(menu, v, gap, has, x, y, w, h, from_keyboard));
    }
    pub fn close(&mut self) {
        ffi::menu_close(self.menu.pin_mut());
    }
    pub fn is_open(&self) -> bool {
        ffi::menu_is_open(&self.menu)
    }
    /// Removes every row.
    pub fn clear(&mut self) {
        ffi::menu_clear(self.menu.pin_mut());
    }
    /// Call after changing rows of an open menu.
    pub fn items_changed(&mut self) {
        ffi::menu_items_changed(self.menu.pin_mut());
    }
    pub fn set_item_text(&mut self, index: usize, text: &str) {
        ffi::menu_set_item_text(self.menu.pin_mut(), index, text);
    }
    pub fn set_item_enabled(&mut self, index: usize, enabled: bool) {
        crate::ffi::menu_set_item_enabled(self.menu.pin_mut(), index, enabled);
    }
    pub fn set_item_visible(&mut self, index: usize, visible: bool) {
        ffi::menu_set_item_visible(self.menu.pin_mut(), index, visible);
    }
    pub fn set_item_checked(&mut self, index: usize, checked: bool) {
        crate::ffi::menu_set_item_checked(self.menu.pin_mut(), index, checked);
    }
    pub fn set_item_state(&mut self, index: usize, state: MenuItemState) {
        ffi::menu_set_item_state(self.menu.pin_mut(), index, state as i32);
    }
    /// The shortcut text drawn at the end of the row.
    pub fn set_item_shortcut_text(&mut self, index: usize, text: &str) {
        ffi::menu_set_item_shortcut(self.menu.pin_mut(), index, text);
    }
    pub fn set_item_icon(&mut self, index: usize, icon: &str) {
        ffi::menu_set_item_icon(self.menu.pin_mut(), index, icon);
    }
    /// A text glyph drawn as the row's icon, in `set_item_font_family`'s font.
    pub fn set_item_glyph(&mut self, index: usize, glyph: &str) {
        ffi::menu_set_item_glyph(self.menu.pin_mut(), index, glyph);
    }
    pub fn set_item_font_family(&mut self, index: usize, family: &str) {
        ffi::menu_set_item_font_family(self.menu.pin_mut(), index, family);
    }
    pub fn set_item_maximum_width(&mut self, index: usize, width: f64) {
        ffi::menu_set_item_maximum_width(self.menu.pin_mut(), index, width);
    }
    pub fn set_minimum_width(&mut self, width: f64) {
        ffi::menu_set_minimum_width(self.menu.pin_mut(), width);
    }
    /// Style as the list of a combo box.
    pub fn set_drop_down(&mut self, drop_down: bool) {
        ffi::menu_set_drop_down(self.menu.pin_mut(), drop_down);
    }
    /// An arrow on `edge` pointing at `target` (window coordinates), like a popover.
    pub fn set_arrow(&mut self, edge: ArrowEdge, target: Point) {
        ffi::menu_set_arrow(self.menu.pin_mut(), edge as i32, target.x, target.y);
    }
    pub fn set_arrow_size(&mut self, width: f64, length: f64) {
        ffi::menu_set_arrow_size(self.menu.pin_mut(), width, length);
    }
    pub fn set_continuous_corners(&mut self, continuous: bool) {
        ffi::menu_set_continuous_corners(self.menu.pin_mut(), continuous);
    }
    /// The area of the screen the menu must stay in, instead of the whole screen.
    pub fn set_available_geometry(&mut self, area: Option<Rect>) {
        let (has, x, y, w, h) = rect_args(area);
        ffi::menu_set_available_geometry(self.menu.pin_mut(), has, x, y, w, h);
    }
    /// The size the menu opens at in `window`.
    pub fn implicit_size(&mut self, window: &mut Window) -> Size {
        size_of(ffi::menu_implicit_size(self.menu.pin_mut(), window.win()))
    }
    pub fn minimum_edge_length(&self) -> f64 {
        ffi::menu_minimum_edge_length(&self.menu)
    }
    pub fn on_closed(&mut self, f: impl FnMut() + 'static) {
        ffi::menu_on_closed(self.menu.pin_mut(), unit(f));
    }
    /// Called each time before the menu opens, to change its rows.
    pub fn on_about_to_show(&mut self, f: impl FnMut() + 'static) {
        ffi::menu_on_about_to_show(self.menu.pin_mut(), unit(f));
    }
    pub fn on_navigate_left(&mut self, f: impl FnMut() + 'static) {
        ffi::menu_on_navigate_left(self.menu.pin_mut(), unit(f));
    }
    pub fn on_navigate_right(&mut self, f: impl FnMut() + 'static) {
        ffi::menu_on_navigate_right(self.menu.pin_mut(), unit(f));
    }
}

impl Default for Menu {
    fn default() -> Self {
        Menu::build(|_| {})
    }
}

impl<'b> MenuItem<'b> {
    /// Replaces the row's text.
    pub fn text(self, text: &str) -> Self {
        ffi::menu_set_item_text(self.menu_p(), self.index, text);
        self
    }
    pub fn visible(self, visible: bool) -> Self {
        ffi::menu_set_item_visible(self.menu_p(), self.index, visible);
        self
    }
    pub fn state(self, state: MenuItemState) -> Self {
        ffi::menu_set_item_state(self.menu_p(), self.index, state as i32);
        self
    }
    /// Shortcut text drawn at the end of the row (the key itself is [`key`](Self::key)).
    pub fn shortcut_text(self, text: &str) -> Self {
        ffi::menu_set_item_shortcut(self.menu_p(), self.index, text);
        self
    }
    pub fn icon(self, icon: &str) -> Self {
        ffi::menu_set_item_icon(self.menu_p(), self.index, icon);
        self
    }
    pub fn glyph(self, glyph: &str) -> Self {
        ffi::menu_set_item_glyph(self.menu_p(), self.index, glyph);
        self
    }
    pub fn font_family(self, family: &str) -> Self {
        ffi::menu_set_item_font_family(self.menu_p(), self.index, family);
        self
    }
    pub fn maximum_width(self, width: f64) -> Self {
        ffi::menu_set_item_maximum_width(self.menu_p(), self.index, width);
        self
    }
    fn menu_p(&self) -> Pin<&mut crate::ffi::Menu> {
        // SAFETY: as `MenuItem::menu`: the item borrows the builder that owns the menu.
        unsafe { Pin::new_unchecked(&mut *self.ptr.as_ptr()) }
    }
}

// ---------------------------------------------------------------------------------------------
// Popup windows
// ---------------------------------------------------------------------------------------------

impl Window {
    /// A popup window next to a rectangle of `parent`. With `grab` it takes the keyboard and
    /// pointer, and closes when the user clicks elsewhere. When `parent` is destroyed the popup
    /// stays but is no longer a popup of anything.
    pub fn popup(parent: &mut Window, placement: PopupPlacement, grab: bool) -> Window {
        let win = ffi::popup_window_new(parent.win(), &placement.to_vec(), grab);
        let win_ptr = std::ptr::NonNull::new(win.as_mut_ptr()).expect("toolkit returned a null popup");
        Window {
            win,
            win_ptr,
            main_menu: None,
            alive: AliveNode::new(),
            content_alive: None,
            _app: parent._app.clone(),
        }
    }
    pub fn set_popup_placement(&mut self, placement: PopupPlacement) {
        ffi::window_set_popup_placement(self.win(), &placement.to_vec());
    }
    pub fn is_popup(&mut self) -> bool {
        ffi::window_is_popup(&*self.win())
    }
}

/// A floating panel under a view, such as the list of a combo box, holding any content.
pub struct DropDownPopup {
    inner: UniquePtr<ffi::DropDownPopup>,
    alive: Alive,
    content: Option<Alive>,
}

impl DropDownPopup {
    pub fn new() -> DropDownPopup {
        DropDownPopup { inner: ffi::make_drop_down_popup(), alive: AliveNode::new(), content: None }
    }
    /// Replaces the content; the old content's handles go dead.
    pub fn set_content<K>(&mut self, content: Root<K>) -> Handle<K> {
        if let Some(old) = self.content.replace(content.alive().clone()) {
            old.kill();
        }
        let handle = (*content).clone();
        let view = content.adopt(&self.alive);
        ffi::drop_down_set_content(self.inner.pin_mut(), view);
        handle
    }
    pub fn content(&mut self) -> Option<Handle<AnyView>> {
        let ptr = unsafe { ffi::drop_down_content(self.inner.pin_mut()) };
        crate::handle_for(ptr, &self.alive)
    }
    /// Opens under `view` (or `rect` of it), `gap` pixels away.
    pub fn popup_for<K>(&mut self, view: &Handle<K>, gap: f64, rect: Option<Rect>) {
        let (has, x, y, w, h) = rect_args(rect);
        let popup = self.inner.pin_mut();
        view.with(|v| ffi::drop_down_popup_for(popup, v, gap, has, x, y, w, h));
    }
    pub fn close(&mut self) {
        ffi::drop_down_close(self.inner.pin_mut());
    }
    pub fn is_open(&self) -> bool {
        ffi::drop_down_is_open(&self.inner)
    }
    /// Re-measures the content after it changed.
    pub fn update_size(&mut self) {
        ffi::drop_down_update_size(self.inner.pin_mut());
    }
    pub fn on_closed(&mut self, f: impl FnMut() + 'static) {
        ffi::drop_down_on_closed(self.inner.pin_mut(), unit(f));
    }
}

impl Default for DropDownPopup {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for DropDownPopup {
    fn drop(&mut self) {
        self.alive.kill();
    }
}

// ---------------------------------------------------------------------------------------------
// Clipboard
// ---------------------------------------------------------------------------------------------

/// Which selection a clipboard call is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipboardMode {
    /// The one copy and paste use.
    Clipboard = 0,
    /// The primary selection (middle-click paste), where the compositor has one.
    Selection = 1,
}

/// Data in several formats, as put on the clipboard.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MimeData {
    entries: Vec<(String, Vec<u8>)>,
}

impl MimeData {
    pub fn new() -> MimeData {
        MimeData::default()
    }
    pub fn set_data(&mut self, mime_type: &str, bytes: Vec<u8>) {
        self.entries.retain(|e| e.0 != mime_type);
        self.entries.push((mime_type.to_string(), bytes));
    }
    pub fn data(&self, mime_type: &str) -> Option<&[u8]> {
        self.entries.iter().find(|e| e.0 == mime_type).map(|e| e.1.as_slice())
    }
    pub fn set_text(&mut self, text: &str) {
        self.set_data("text/plain;charset=utf-8", text.as_bytes().to_vec());
    }
    pub fn text(&self) -> Option<String> {
        self.data("text/plain;charset=utf-8").map(|b| String::from_utf8_lossy(b).into_owned())
    }
    pub fn set_urls(&mut self, urls: &[&str]) {
        let list: String = urls.iter().map(|u| format!("{u}\r\n")).collect();
        self.set_data("text/uri-list", list.into_bytes());
    }
    pub fn urls(&self) -> Vec<String> {
        self.data("text/uri-list")
            .map(|b| {
                String::from_utf8_lossy(b)
                    .lines()
                    .filter(|l| !l.is_empty() && !l.starts_with('#'))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }
    pub fn formats(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.0.as_str()).collect()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The system clipboard. All calls are for the UI thread.
pub struct Clipboard;

impl Clipboard {
    pub fn set_text(text: &str, mode: ClipboardMode) {
        ffi::clipboard_set_text(text, mode as i32);
    }
    /// Reads the text asynchronously; the closure gets it (empty when there is none).
    pub fn request_text(mode: ClipboardMode, f: impl FnOnce(String) + 'static) {
        let mut f = Some(f);
        ffi::clipboard_request_text(
            mode as i32,
            Box::new(StrCb(Box::new(move |s| {
                if let Some(f) = f.take() {
                    f(s.to_string())
                }
            }))),
        );
    }
    pub fn set_mime_data(data: &MimeData, mode: ClipboardMode) {
        let entries = data.entries.iter().map(|e| ffi::MimeEntry { mime: e.0.clone(), data: e.1.clone() }).collect();
        ffi::clipboard_set_mime_data(entries, mode as i32);
    }
    pub fn clear(mode: ClipboardMode) {
        ffi::clipboard_clear(mode as i32);
    }
    pub fn mime_types(mode: ClipboardMode) -> Vec<String> {
        ffi::clipboard_mime_types(mode as i32)
    }
    pub fn has_text(mode: ClipboardMode) -> bool {
        ffi::clipboard_has_text(mode as i32)
    }
    /// Reads one format asynchronously; `None` when it is not there.
    pub fn request_data(mime_type: &str, mode: ClipboardMode, f: impl FnOnce(Option<Vec<u8>>) + 'static) {
        let mut f = Some(f);
        ffi::clipboard_request_data(
            mime_type,
            mode as i32,
            Box::new(DataCb(Box::new(move |d| {
                if let Some(f) = f.take() {
                    f(d)
                }
            }))),
        );
    }
    /// This application put the current data there.
    pub fn owns_data(mode: ClipboardMode) -> bool {
        ffi::clipboard_owns_data(mode as i32)
    }
    pub fn supports_selection() -> bool {
        ffi::clipboard_supports_selection()
    }
    /// Called when the clipboard or selection changes. Replaces the previous handler.
    pub fn on_changed(mut f: impl FnMut(ClipboardMode) + 'static) {
        ffi::clipboard_on_changed(Box::new(IntCb(Box::new(move |m| {
            f(if m == 1 { ClipboardMode::Selection } else { ClipboardMode::Clipboard })
        }))));
    }
}

// ---------------------------------------------------------------------------------------------
// Drag and drop
// ---------------------------------------------------------------------------------------------

/// What a drop does with the data.
pub mod drop_action {
    pub const NONE: u32 = 0;
    pub const COPY: u32 = 1;
    pub const MOVE: u32 = 2;
    pub const ASK: u32 = 4;
}

/// What a drag offers.
pub struct DragSource {
    /// Formats the data can be given in.
    pub mime_types: Vec<String>,
    /// The bytes for a format, asked for when the drop happens.
    pub data: Box<dyn FnMut(&str) -> Vec<u8>>,
    /// Allowed [`drop_action`]s.
    pub actions: u32,
    /// Where the pointer is on the drag image, in logical pixels of the image.
    pub hot_spot: Point,
    /// Drawn at the pointer, its hot spot under it; device pixels at `icon_scale`.
    pub icon: Option<crate::Bitmap>,
    pub icon_scale: f64,
    /// The drop was taken, with the [`drop_action`] chosen.
    pub on_finished: Option<Box<dyn FnMut(u32)>>,
    /// The drag is over: the action and whether it was dropped on a target.
    pub on_ended: Option<Box<dyn FnMut(u32, bool)>>,
}

impl DragSource {
    pub fn new(mime_types: &[&str], data: impl FnMut(&str) -> Vec<u8> + 'static) -> DragSource {
        DragSource {
            mime_types: mime_types.iter().map(|s| s.to_string()).collect(),
            data: Box::new(data),
            actions: drop_action::COPY,
            hot_spot: Point::default(),
            icon: None,
            icon_scale: 1.0,
            on_finished: None,
            on_ended: None,
        }
    }
}

/// A view that accepts files dragged onto it.
pub struct FileDropArea;

impl<K: Container> Handle<K> {
    pub fn file_drop_area(&self) -> Handle<FileDropArea> {
        self.child(ffi::make_file_drop_area())
    }
}

impl<K> Handle<K> {
    /// Starts dragging from this view; call it from a pointer press. `false` when no drag could
    /// start.
    pub fn start_drag(&self, source: DragSource) -> bool {
        let DragSource { mime_types, data, actions, hot_spot, icon, icon_scale, on_finished, on_ended } = source;
        let icon = match icon {
            Some(b) => b.inner,
            None => cxx::UniquePtr::null(),
        };
        let (has_finished, finished) = match on_finished {
            Some(mut f) => (true, Box::new(IntCb(Box::new(move |a| f(a as u32)))) as Box<IntCb>),
            None => (false, Box::new(IntCb(Box::new(|_| {})))),
        };
        let (has_ended, ended) = match on_ended {
            Some(mut f) => (true, Box::new(IntBoolCb(Box::new(move |a, d| f(a as u32, d)))) as Box<IntBoolCb>),
            None => (false, Box::new(IntBoolCb(Box::new(|_, _| {})))),
        };
        self.with(|v| {
            ffi::view_start_drag(
                v,
                mime_types,
                Box::new(DragDataCb(data)),
                actions,
                hot_spot.x,
                hot_spot.y,
                icon,
                icon_scale,
                has_finished,
                finished,
                has_ended,
                ended,
            )
        })
        .unwrap_or(false)
    }
}

impl Handle<FileDropArea> {
    /// Which dropped URLs to take; the default takes all.
    pub fn set_filter(&self, f: impl FnMut(&str) -> bool + 'static) {
        self.with(|v| ffi::drop_area_set_filter(v, Box::new(UrlPred(Box::new(f)))));
    }
    /// Files were dropped: their `file://` URLs.
    pub fn on_dropped(&self, f: impl FnMut(Vec<String>) + 'static) {
        self.with(|v| ffi::drop_area_on_dropped(v, Box::new(StrListCb(Box::new(f)))));
    }
    pub fn on_contains_drag_changed(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::drop_area_on_contains_drag_changed(v, unit(f)));
    }
    /// The [`drop_action`] offered to the source.
    pub fn set_action(&self, action: u32) {
        self.with(|v| ffi::drop_area_set_action(v, action));
    }
    /// A drag that can be dropped here is over the view.
    pub fn contains_drag(&self) -> bool {
        self.with(|v| ffi::drop_area_contains_drag(&*v)).unwrap_or(false)
    }
}

// ---------------------------------------------------------------------------------------------
// Subsurface
// ---------------------------------------------------------------------------------------------

/// Whether a subsurface is drawn below or above its window's own content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stacking {
    Below = 0,
    Above = 1,
}

/// A Wayland subsurface of a window the application draws with its own GL (a video, a 3D view).
/// The `usize` values are raw EGL / Wayland pointers, for code that links to those libraries;
/// the object itself must stay on the UI thread.
pub struct Subsurface {
    inner: Option<UniquePtr<ffi::Subsurface>>,
    parent: Alive,
}

impl Subsurface {
    pub fn new(window: &mut Window, stacking: Stacking) -> Subsurface {
        let parent = window.alive.clone();
        Subsurface { inner: Some(ffi::make_subsurface(window.win(), stacking as i32)), parent }
    }
    fn s(&mut self) -> Option<Pin<&mut ffi::Subsurface>> {
        if !self.parent.is_alive() {
            return None;
        }
        self.inner.as_mut().map(|i| i.pin_mut())
    }
    /// `false` if the compositor refused the subsurface (or the window is gone).
    pub fn is_valid(&mut self) -> bool {
        self.s().map_or(false, |s| ffi::subsurface_is_valid(&*s))
    }
    pub fn set_geometry(&mut self, rect: Rect) {
        if let Some(s) = self.s() {
            ffi::subsurface_set_geometry(s, rect.x, rect.y, rect.width, rect.height);
        }
    }
    pub fn geometry(&mut self) -> Rect {
        self.s().map_or_else(Rect::default, |s| rect_of(ffi::subsurface_geometry(&*s)))
    }
    pub fn set_opaque(&mut self, opaque: bool) {
        if let Some(s) = self.s() {
            ffi::subsurface_set_opaque(s, opaque);
        }
    }
    pub fn set_stacking(&mut self, stacking: Stacking) {
        if let Some(s) = self.s() {
            ffi::subsurface_set_stacking(s, stacking as i32);
        }
    }
    pub fn set_buffer_scale(&mut self, scale: f64) {
        if let Some(s) = self.s() {
            ffi::subsurface_set_buffer_scale(s, scale);
        }
    }
    /// The device pixel size changed (after `resize_timeout`).
    pub fn on_resize(&mut self, f: impl FnMut(i32, i32) + 'static) {
        if let Some(s) = self.s() {
            ffi::subsurface_on_resize(s, Box::new(IntIntCb(Box::new(f))));
        }
    }
    pub fn set_resize_timeout_ms(&mut self, ms: i32) {
        if let Some(s) = self.s() {
            ffi::subsurface_set_resize_timeout(s, ms);
        }
    }
    /// `eglGetProcAddress`; 0 when unknown.
    pub fn get_proc_address(name: &str) -> usize {
        ffi::subsurface_get_proc_address(name)
    }
    /// The `EGLDisplay`, or 0.
    pub fn egl_display(&mut self) -> usize {
        self.s().map_or(0, |s| ffi::subsurface_egl_display(&*s))
    }
    /// The `wl_display*` of the application.
    pub fn wayland_display() -> usize {
        ffi::subsurface_wayland_display()
    }
    /// Makes the subsurface's own EGL context current on this thread.
    pub fn make_current(&mut self) -> bool {
        self.s().map_or(false, ffi::subsurface_make_current)
    }
    /// Makes the given `EGLContext` current on this thread.
    ///
    /// # Safety
    /// `egl_context` must be a valid `EGLContext` of this display.
    pub unsafe fn make_current_with(&mut self, egl_context: usize) -> bool {
        self.s().map_or(false, |s| ffi::subsurface_make_current_with(s, egl_context))
    }
    pub fn done_current(&mut self) {
        if let Some(s) = self.s() {
            ffi::subsurface_done_current(s);
        }
    }
    /// Starts a frame; the device pixel size to draw at.
    pub fn begin_frame(&mut self) -> Option<(i32, i32)> {
        let v = ffi::subsurface_begin_frame(self.s()?);
        (v.len() == 2).then(|| (v[0], v[1]))
    }
    /// # Safety
    /// `egl_context` must be a valid `EGLContext` of this display.
    pub unsafe fn begin_frame_with(&mut self, egl_context: usize) -> Option<(i32, i32)> {
        let v = ffi::subsurface_begin_frame_with(self.s()?, egl_context);
        (v.len() == 2).then(|| (v[0], v[1]))
    }
    /// Presents the frame.
    pub fn end_frame(&mut self) -> bool {
        self.s().map_or(false, ffi::subsurface_end_frame)
    }
    /// Waits until the compositor wants the next frame; `false` on timeout.
    pub fn wait_for_frame(&mut self, timeout_ms: i32) -> bool {
        self.s().map_or(false, |s| ffi::subsurface_wait_for_frame(s, timeout_ms))
    }
    pub fn wake_up(&mut self) {
        if let Some(s) = self.s() {
            ffi::subsurface_wake_up(s);
        }
    }
}

impl Drop for Subsurface {
    fn drop(&mut self) {
        // Its destructor reaches into the window; when the window is gone it is leaked instead.
        if !self.parent.is_alive() {
            if let Some(inner) = self.inner.take() {
                std::mem::forget(inner);
            }
        }
    }
}
