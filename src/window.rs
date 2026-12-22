//! The rest of `Window` and `App`: sizing, state, placement, shortcuts, screens and the other
//! platform integration.

use std::pin::Pin;

use crate::{App, Handle, Menu, Point, Rect, Size, Window};

#[cxx::bridge(namespace = "cutefish_rs_window")]
mod ffi {
    /// One output of the compositor.
    struct ScreenData {
        name: String,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        work_x: f64,
        work_y: f64,
        work_width: f64,
        work_height: f64,
        scale: f64,
        primary: bool,
    }

    extern "Rust" {
        type UnitCb;
        type IntIntCb;
        type IntPointCb;
        type StrCb;
        fn call_unit(cb: &mut UnitCb);
        fn call_int_int(cb: &mut IntIntCb, a: i32, b: i32);
        fn call_int_point(cb: &mut IntPointCb, i: i32, x: f64, y: f64);
        fn call_str(cb: &mut StrCb, s: &str);
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/window_shim.h");

        #[namespace = "cutefish::ui"]
        type View = crate::ffi::View;
        #[namespace = "cutefish::ui"]
        type Window = crate::ffi::Window;
        #[namespace = "cutefish::ui"]
        type Application = crate::ffi::Application;
        #[namespace = "cutefish::ui"]
        type Menu = crate::ffi::Menu;

        fn window_set_maximum_size(window: Pin<&mut Window>, width: f64, height: f64);
        fn window_set_fits_content_height(window: Pin<&mut Window>, a1: bool);
        fn window_set_hinted_text_layout(window: Pin<&mut Window>, a1: bool);
        fn window_hinted_text_layout(window: &Window) -> bool;
        fn window_set_resize_around_center(window: Pin<&mut Window>, a1: bool);
        fn window_set_restore_id(window: Pin<&mut Window>, a1: &str);
        fn window_set_placement_anchor(window: Pin<&mut Window>, has: bool, x: f64, y: f64, w: f64, h: f64, anchor: i32, gravity: i32);
        fn window_set_casts_shadow(window: Pin<&mut Window>, a1: bool);
        fn window_set_opacity(window: Pin<&mut Window>, a1: f64);
        fn window_set_input_transparent(window: Pin<&mut Window>, a1: bool);
        fn window_set_full_screen_bars(window: Pin<&mut Window>, height: i32, push: bool);
        fn window_set_full_screen_reveal_handler(window: Pin<&mut Window>, a1: Box<IntIntCb>);
        fn window_hold_presentation(window: Pin<&mut Window>);
        fn window_release_presentation(window: Pin<&mut Window>);
        fn window_set_screen_position(window: Pin<&mut Window>, x: f64, y: f64) -> bool;
        fn window_screen_position(window: &Window) -> Vec<f64>;
        fn window_on_screen_position_changed(window: Pin<&mut Window>, a1: Box<UnitCb>);
        fn window_set_user_resizable(window: Pin<&mut Window>, a1: bool);
        fn window_set_skip_taskbar(window: Pin<&mut Window>, a1: bool);
        fn window_set_always_on_top(window: Pin<&mut Window>, a1: bool);
        fn window_set_level(window: Pin<&mut Window>, a1: i32);
        fn window_set_header_dark_mode(window: Pin<&mut Window>, mode: i32);
        fn window_header_dark_mode(window: &Window) -> i32;
        fn window_hide(window: Pin<&mut Window>);
        fn window_is_hidden(window: &Window) -> bool;
        fn window_start_move(window: Pin<&mut Window>);
        fn window_set_maximized(window: Pin<&mut Window>, a1: bool);
        fn window_set_full_screen(window: Pin<&mut Window>, a1: bool);
        fn window_minimize(window: Pin<&mut Window>);
        fn window_hide_application(window: Pin<&mut Window>);
        fn window_set_transient_parent(window: Pin<&mut Window>, parent: Pin<&mut Window>, modal: bool);
        fn window_clear_transient_parent(window: Pin<&mut Window>);
        fn window_set_transient_for_foreign(window: Pin<&mut Window>, handle: &str, modal: bool);
        fn window_set_desktop_role(window: Pin<&mut Window>, output: &str) -> bool;
        fn window_set_desktop_output(window: Pin<&mut Window>, output: &str);
        fn window_activate_desktop(window: Pin<&mut Window>);
        fn window_work_area(window: &Window) -> Vec<f64>;
        fn window_on_work_area_changed(window: Pin<&mut Window>, a1: Box<UnitCb>);
        fn window_available_size(window: &Window) -> Vec<f64>;
        fn window_set_restores_size(window: Pin<&mut Window>, id: &str);
        fn window_states(window: &Window) -> u32;
        fn window_is_interactively_resized(window: &Window) -> bool;
        fn window_scale(window: &Window) -> f64;
        fn window_has_keyboard_focus(window: &Window) -> bool;
        fn window_screen_size(window: &Window) -> Vec<f64>;
        fn window_size(window: &Window) -> Vec<f64>;
        fn window_is_active(window: &Window) -> bool;
        fn window_activate(window: Pin<&mut Window>);
        fn window_activate_with_token(window: Pin<&mut Window>, token: &str);
        fn window_export_handle(window: Pin<&mut Window>, a1: Box<StrCb>);
        fn window_request_activation_token(window: Pin<&mut Window>, a1: Box<StrCb>);
        fn window_request_layout(window: Pin<&mut Window>);
        fn window_request_paint(window: Pin<&mut Window>);
        unsafe fn window_focus_view(window: &Window) -> *mut View;
        unsafe fn window_overlay(window: Pin<&mut Window>) -> *mut View;
        fn window_add_shortcut(window: Pin<&mut Window>, modifiers: u32, key: u32, a3: Box<UnitCb>) -> i32;
        fn window_remove_shortcut(window: Pin<&mut Window>, id: i32);
        fn window_layout_dump(window: &Window) -> String;
        fn window_frame_statistics(window: &Window) -> Vec<u64>;
        fn window_on_states_changed(window: Pin<&mut Window>, a1: Box<UnitCb>);
        fn window_on_interactive_resize_changed(window: Pin<&mut Window>, a1: Box<UnitCb>);
        fn window_on_active_changed(window: Pin<&mut Window>, a1: Box<UnitCb>);
        fn window_on_pointer_pressed(window: Pin<&mut Window>, a1: Box<IntPointCb>);
        fn window_pointer_inside(window: &Window) -> bool;
        fn window_pointer_position(window: &Window) -> Vec<f64>;
        fn window_frame_time_ns(window: &Window) -> u64;
        fn window_refresh_ns(window: &Window) -> u64;
        fn app_set_whole_scale_rendering(view: bool);
        fn app_whole_scale_rendering() -> bool;
        fn app_set_output_scale_composition(view: bool);
        fn app_output_scale_composition() -> bool;
        fn app_arguments(app: &Application) -> Vec<String>;
        fn app_application_id(app: &Application) -> String;
        fn app_take_activation_token(app: Pin<&mut Application>) -> String;
        fn app_set_activation_token(app: Pin<&mut Application>, a1: &str);
        fn app_is_connection_lost(app: &Application) -> bool;
        fn app_window_count(app: &Application) -> usize;
        fn app_can_send_keys(app: &Application) -> bool;
        fn app_send_key(app: Pin<&mut Application>, evdev_code: u32, pressed: bool) -> bool;
        fn app_screens(app: &Application) -> Vec<ScreenData>;
        fn app_on_screens_changed(app: Pin<&mut Application>, a1: Box<UnitCb>);
        fn app_on_language_changed(app: Pin<&mut Application>, a1: Box<UnitCb>);
        fn app_set_language_environment(app: Pin<&mut Application>, names: Vec<String>, values: Vec<String>);
        fn window_set_main_menu(window: Pin<&mut Window>, menu: Pin<&mut Menu>);
        fn app_set_dock_menu(app: Pin<&mut Application>, menu: Pin<&mut Menu>);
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
pub(crate) struct IntIntCb(Box<dyn FnMut(i32, i32)>);
pub(crate) struct IntPointCb(Box<dyn FnMut(i32, f64, f64)>);
pub(crate) struct StrCb(Box<dyn FnMut(&str)>);

fn call_unit(cb: &mut UnitCb) {
    guard(|| (cb.0)())
}
fn call_int_int(cb: &mut IntIntCb, a: i32, b: i32) {
    guard(|| (cb.0)(a, b))
}
fn call_int_point(cb: &mut IntPointCb, i: i32, x: f64, y: f64) {
    guard(|| (cb.0)(i, x, y))
}
fn call_str(cb: &mut StrCb, s: &str) {
    guard(|| (cb.0)(s))
}

fn unit(f: impl FnMut() + 'static) -> Box<UnitCb> {
    Box::new(UnitCb(Box::new(f)))
}
fn v2(v: Vec<f64>) -> (f64, f64) {
    (v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0))
}
fn rect(v: Vec<f64>) -> Rect {
    let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
    Rect::new(g(0), g(1), g(2), g(3))
}

macro_rules! plain_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident = $n:expr),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($v = $n),* }
    };
}

plain_enum!(
    /// Stacking of a window relative to others.
    WindowLevel { Normal = 0, Floating = 1, AboveDock = 2 }
);
plain_enum!(
    /// An edge or corner of a rectangle, for popup and anchored placement.
    PopupAnchor {
        Center = 0, Top = 1, Bottom = 2, Left = 3, Right = 4, TopLeft = 5, BottomLeft = 6,
        TopRight = 7, BottomRight = 8,
    }
);
plain_enum!(MouseButton { Left = 0, Right = 1, Middle = 2, Back = 3, Forward = 4 });

impl MouseButton {
    fn from_i32(v: i32) -> MouseButton {
        match v {
            1 => MouseButton::Right,
            2 => MouseButton::Middle,
            3 => MouseButton::Back,
            4 => MouseButton::Forward,
            _ => MouseButton::Left,
        }
    }
}

/// What the compositor says about a window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowStates {
    pub activated: bool,
    pub maximized: bool,
    pub full_screen: bool,
    pub tiled: bool,
}

/// Frame counters of a window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameStatistics {
    pub first_swap_ns: u64,
    pub first_presented_ns: u64,
    pub rendered: u64,
    pub presented: u64,
    pub discarded: u64,
}

/// One output (monitor).
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub name: String,
    pub geometry: Rect,
    /// The part of the screen not covered by panels.
    pub work_area: Rect,
    pub scale: f64,
    pub primary: bool,
}

/// An identifier for a window shortcut, for [`Window::remove_shortcut`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutId(i32);

impl Window {
    pub fn set_maximum_size(&mut self, width: f64, height: f64) {
        ffi::window_set_maximum_size(self.win(), width, height);
    }
    /// The window's height follows its content's.
    pub fn set_fits_content_height(&mut self, fits: bool) {
        ffi::window_set_fits_content_height(self.win(), fits);
    }
    pub fn set_hinted_text_layout(&mut self, hinted: bool) {
        ffi::window_set_hinted_text_layout(self.win(), hinted);
    }
    pub fn hinted_text_layout(&mut self) -> bool {
        ffi::window_hinted_text_layout(&*self.win())
    }
    pub fn set_resize_around_center(&mut self, around_center: bool) {
        ffi::window_set_resize_around_center(self.win(), around_center);
    }
    /// Remembers the window's size and position under `id` between runs.
    pub fn set_restore_id(&mut self, id: &str) {
        ffi::window_set_restore_id(self.win(), id);
    }
    /// Only the size is remembered under `id`.
    pub fn set_restores_size(&mut self, id: &str) {
        ffi::window_set_restores_size(self.win(), id);
    }
    /// Places the window relative to a rectangle of its transient parent.
    pub fn set_placement_anchor(&mut self, anchor: Option<(Rect, PopupAnchor, PopupAnchor)>) {
        match anchor {
            Some((r, a, g)) => {
                ffi::window_set_placement_anchor(self.win(), true, r.x, r.y, r.width, r.height, a as i32, g as i32)
            }
            None => ffi::window_set_placement_anchor(self.win(), false, 0.0, 0.0, 0.0, 0.0, 0, 0),
        }
    }
    pub fn set_casts_shadow(&mut self, casts: bool) {
        ffi::window_set_casts_shadow(self.win(), casts);
    }
    pub fn set_opacity(&mut self, opacity: f64) {
        ffi::window_set_opacity(self.win(), opacity);
    }
    /// Clicks go through the window.
    pub fn set_input_transparent(&mut self, transparent: bool) {
        ffi::window_set_input_transparent(self.win(), transparent);
    }
    pub fn set_full_screen_bars(&mut self, height: i32, push: bool) {
        ffi::window_set_full_screen_bars(self.win(), height, push);
    }
    /// The bars of a full-screen window slide in: `(offset, duration in ms)`.
    pub fn on_full_screen_reveal(&mut self, f: impl FnMut(i32, i32) + 'static) {
        ffi::window_set_full_screen_reveal_handler(self.win(), Box::new(IntIntCb(Box::new(f))));
    }
    /// Stops new frames reaching the screen until [`release_presentation`](Self::release_presentation).
    pub fn hold_presentation(&mut self) {
        ffi::window_hold_presentation(self.win());
    }
    pub fn release_presentation(&mut self) {
        ffi::window_release_presentation(self.win());
    }
    /// Asks for a screen position; `false` when the compositor does not allow it.
    pub fn set_screen_position(&mut self, position: Point) -> bool {
        ffi::window_set_screen_position(self.win(), position.x, position.y)
    }
    pub fn screen_position(&mut self) -> Option<Point> {
        let v = ffi::window_screen_position(&*self.win());
        (v.len() == 2).then(|| Point::new(v[0], v[1]))
    }
    pub fn on_screen_position_changed(&mut self, f: impl FnMut() + 'static) {
        ffi::window_on_screen_position_changed(self.win(), unit(f));
    }
    pub fn set_user_resizable(&mut self, resizable: bool) {
        ffi::window_set_user_resizable(self.win(), resizable);
    }
    pub fn set_skip_taskbar(&mut self, skip: bool) {
        ffi::window_set_skip_taskbar(self.win(), skip);
    }
    pub fn set_always_on_top(&mut self, on_top: bool) {
        ffi::window_set_always_on_top(self.win(), on_top);
    }
    pub fn set_level(&mut self, level: WindowLevel) {
        ffi::window_set_level(self.win(), level as i32);
    }
    /// `None` follows the system.
    pub fn set_header_dark_mode(&mut self, dark: Option<bool>) {
        ffi::window_set_header_dark_mode(self.win(), dark.map_or(-1, |d| d as i32));
    }
    pub fn header_dark_mode(&mut self) -> bool {
        ffi::window_header_dark_mode(&*self.win()) != 0
    }
    pub fn hide(&mut self) {
        ffi::window_hide(self.win());
    }
    pub fn is_hidden(&mut self) -> bool {
        ffi::window_is_hidden(&*self.win())
    }
    /// Starts an interactive move; call it from a pointer press.
    pub fn start_move(&mut self) {
        ffi::window_start_move(self.win());
    }
    pub fn set_maximized(&mut self, maximized: bool) {
        ffi::window_set_maximized(self.win(), maximized);
    }
    pub fn set_full_screen(&mut self, full_screen: bool) {
        ffi::window_set_full_screen(self.win(), full_screen);
    }
    pub fn minimize(&mut self) {
        ffi::window_minimize(self.win());
    }
    pub fn hide_application(&mut self) {
        ffi::window_hide_application(self.win());
    }
    /// Makes this window a child of `parent` (kept above it); `modal` blocks the parent. When the
    /// parent is destroyed the link is dropped.
    pub fn set_transient_parent(&mut self, parent: &mut Window, modal: bool) {
        let parent_ptr = parent.win_ptr;
        // SAFETY: a different window (the C++ side ignores a window as its own parent); one call.
        let parent = unsafe { Pin::new_unchecked(&mut *parent_ptr.as_ptr()) };
        ffi::window_set_transient_parent(self.win(), parent, modal);
    }
    pub fn clear_transient_parent(&mut self) {
        ffi::window_clear_transient_parent(self.win());
    }
    /// Makes this window transient for a window of another process (see [`export_handle`](Self::export_handle)).
    pub fn set_transient_for_foreign(&mut self, handle: &str, modal: bool) {
        ffi::window_set_transient_for_foreign(self.win(), handle, modal);
    }
    /// Turns the window into the desktop background of an output (a wallpaper or desktop
    /// window); `false` when the compositor does not support it.
    pub fn set_desktop_role(&mut self, output: &str) -> bool {
        ffi::window_set_desktop_role(self.win(), output)
    }
    pub fn set_desktop_output(&mut self, output: &str) {
        ffi::window_set_desktop_output(self.win(), output);
    }
    pub fn activate_desktop(&mut self) {
        ffi::window_activate_desktop(self.win());
    }
    /// The screen area free of panels, once the window is shown.
    pub fn work_area(&mut self) -> Rect {
        rect(ffi::window_work_area(&*self.win()))
    }
    pub fn on_work_area_changed(&mut self, f: impl FnMut() + 'static) {
        ffi::window_on_work_area_changed(self.win(), unit(f));
    }
    pub fn available_size(&mut self) -> Size {
        let (w, h) = v2(ffi::window_available_size(&*self.win()));
        Size::new(w, h)
    }
    pub fn states(&mut self) -> WindowStates {
        let s = ffi::window_states(&*self.win());
        WindowStates { activated: s & 1 != 0, maximized: s & 2 != 0, full_screen: s & 4 != 0, tiled: s & 8 != 0 }
    }
    pub fn is_interactively_resized(&mut self) -> bool {
        ffi::window_is_interactively_resized(&*self.win())
    }
    /// The scale factor of the output the window is on.
    pub fn scale(&mut self) -> f64 {
        ffi::window_scale(&*self.win())
    }
    pub fn has_keyboard_focus(&mut self) -> bool {
        ffi::window_has_keyboard_focus(&*self.win())
    }
    pub fn screen_size(&mut self) -> Size {
        let (w, h) = v2(ffi::window_screen_size(&*self.win()));
        Size::new(w, h)
    }
    pub fn size(&mut self) -> Size {
        let (w, h) = v2(ffi::window_size(&*self.win()));
        Size::new(w, h)
    }
    pub fn is_active(&mut self) -> bool {
        ffi::window_is_active(&*self.win())
    }
    pub fn activate(&mut self) {
        ffi::window_activate(self.win());
    }
    pub fn activate_with_token(&mut self, token: &str) {
        ffi::window_activate_with_token(self.win(), token);
    }
    /// A handle another process can use with [`set_transient_for_foreign`](Self::set_transient_for_foreign).
    pub fn export_handle(&mut self, f: impl FnMut(&str) + 'static) {
        ffi::window_export_handle(self.win(), Box::new(StrCb(Box::new(f))));
    }
    pub fn request_activation_token(&mut self, f: impl FnMut(&str) + 'static) {
        ffi::window_request_activation_token(self.win(), Box::new(StrCb(Box::new(f))));
    }
    pub fn request_layout(&mut self) {
        ffi::window_request_layout(self.win());
    }
    pub fn request_paint(&mut self) {
        ffi::window_request_paint(self.win());
    }
    /// The view with keyboard focus, of unknown kind.
    pub fn focus_view(&mut self) -> Option<Handle<crate::AnyView>> {
        let ptr = unsafe { ffi::window_focus_view(&*self.win()) };
        crate::handle_for(ptr, &self.alive)
    }
    /// The layer above the content, for floating views. Lives as long as the window.
    pub fn overlay(&mut self) -> Option<Handle<crate::AnyView>> {
        let ptr = unsafe { ffi::window_overlay(self.win()) };
        crate::handle_for(ptr, &self.alive)
    }
    /// A window-wide shortcut; `key` is an xkb keysym, `modifiers` come from [`modifiers`](crate::modifiers).
    pub fn add_shortcut(&mut self, modifiers: u32, key: u32, f: impl FnMut() + 'static) -> ShortcutId {
        ShortcutId(ffi::window_add_shortcut(self.win(), modifiers, key, unit(f)))
    }
    pub fn remove_shortcut(&mut self, id: ShortcutId) {
        ffi::window_remove_shortcut(self.win(), id.0);
    }
    /// The view tree as text, for debugging.
    pub fn layout_dump(&mut self) -> String {
        ffi::window_layout_dump(&*self.win())
    }
    pub fn frame_statistics(&mut self) -> FrameStatistics {
        let v = ffi::window_frame_statistics(&*self.win());
        let g = |i: usize| v.get(i).copied().unwrap_or(0);
        FrameStatistics {
            first_swap_ns: g(0),
            first_presented_ns: g(1),
            rendered: g(2),
            presented: g(3),
            discarded: g(4),
        }
    }
    pub fn on_states_changed(&mut self, f: impl FnMut() + 'static) {
        ffi::window_on_states_changed(self.win(), unit(f));
    }
    pub fn on_interactive_resize_changed(&mut self, f: impl FnMut() + 'static) {
        ffi::window_on_interactive_resize_changed(self.win(), unit(f));
    }
    pub fn on_active_changed(&mut self, f: impl FnMut() + 'static) {
        ffi::window_on_active_changed(self.win(), unit(f));
    }
    pub fn on_pointer_pressed(&mut self, mut f: impl FnMut(Point, MouseButton) + 'static) {
        ffi::window_on_pointer_pressed(
            self.win(),
            Box::new(IntPointCb(Box::new(move |b, x, y| f(Point::new(x, y), MouseButton::from_i32(b))))),
        );
    }
    pub fn pointer_inside(&mut self) -> bool {
        ffi::window_pointer_inside(&*self.win())
    }
    pub fn pointer_position(&mut self) -> Point {
        let (x, y) = v2(ffi::window_pointer_position(&*self.win()));
        Point::new(x, y)
    }
    /// Time of the frame being painted, in nanoseconds.
    pub fn frame_time_ns(&mut self) -> u64 {
        ffi::window_frame_time_ns(&*self.win())
    }
    /// Duration of one refresh of the output, in nanoseconds (0 when unknown).
    pub fn refresh_ns(&mut self) -> u64 {
        ffi::window_refresh_ns(&*self.win())
    }
    /// The menu shown in the global menu bar while this window is active, instead of the
    /// application's.
    pub fn set_main_menu(&mut self, mut menu: Menu) {
        let menu_ptr = menu.ptr();
        // SAFETY: the menu is stored in the window, which outlives the C++ window's use of it.
        ffi::window_set_main_menu(self.win(), unsafe { Pin::new_unchecked(&mut *menu_ptr.as_ptr()) });
        self.main_menu = Some(menu);
    }
}

impl App {
    /// Render at whole scale factors and let the compositor scale (crisper text, more work).
    pub fn set_whole_scale_rendering(enabled: bool) {
        ffi::app_set_whole_scale_rendering(enabled);
    }
    pub fn whole_scale_rendering() -> bool {
        ffi::app_whole_scale_rendering()
    }
    pub fn set_output_scale_composition(enabled: bool) {
        ffi::app_set_output_scale_composition(enabled);
    }
    pub fn output_scale_composition() -> bool {
        ffi::app_output_scale_composition()
    }
    pub fn arguments(&self) -> Vec<String> {
        ffi::app_arguments(&*self.inner.app())
    }
    pub fn application_id(&self) -> String {
        ffi::app_application_id(&*self.inner.app())
    }
    /// The activation token the session started this process with, once.
    pub fn take_activation_token(&self) -> String {
        ffi::app_take_activation_token(self.inner.app())
    }
    pub fn set_activation_token(&self, token: &str) {
        ffi::app_set_activation_token(self.inner.app(), token);
    }
    pub fn is_connection_lost(&self) -> bool {
        ffi::app_is_connection_lost(&*self.inner.app())
    }
    pub fn window_count(&self) -> usize {
        ffi::app_window_count(&*self.inner.app())
    }
    /// The menu of the dock icon.
    pub fn set_dock_menu(&self, mut menu: Menu) {
        let menu_ptr = menu.ptr();
        // SAFETY: kept in `dock_menu` as long as the application is.
        ffi::app_set_dock_menu(self.inner.app(), unsafe { Pin::new_unchecked(&mut *menu_ptr.as_ptr()) });
        *self.inner.dock_menu.borrow_mut() = Some(menu);
    }
    pub fn can_send_keys(&self) -> bool {
        ffi::app_can_send_keys(&*self.inner.app())
    }
    /// Injects a key event (Linux evdev code) into the session, where the compositor allows it.
    pub fn send_key(&self, evdev_code: u32, pressed: bool) -> bool {
        ffi::app_send_key(self.inner.app(), evdev_code, pressed)
    }
    pub fn screens(&self) -> Vec<Screen> {
        ffi::app_screens(&*self.inner.app())
            .into_iter()
            .map(|s| Screen {
                name: s.name,
                geometry: Rect::new(s.x, s.y, s.width, s.height),
                work_area: Rect::new(s.work_x, s.work_y, s.work_width, s.work_height),
                scale: s.scale,
                primary: s.primary,
            })
            .collect()
    }
    /// Replaces the previous handler.
    pub fn on_screens_changed(&self, f: impl FnMut() + 'static) {
        ffi::app_on_screens_changed(self.inner.app(), unit(f));
    }
    /// The session language changed. Replaces the previous handler.
    pub fn on_language_changed(&self, f: impl FnMut() + 'static) {
        ffi::app_on_language_changed(self.inner.app(), unit(f));
    }
    /// Sets the locale variables (`LANG`, `LC_ALL`, ...) the toolkit reads for translations.
    pub fn set_language_environment(&self, variables: &[(&str, &str)]) {
        let names = variables.iter().map(|v| v.0.to_string()).collect();
        let values = variables.iter().map(|v| v.1.to_string()).collect();
        ffi::app_set_language_environment(self.inner.app(), names, values);
    }
}
