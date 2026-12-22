//! Dialogs and small windows: [`DialogWindow`], [`ConfirmDialog`], [`AboutDialog`], [`FileChooser`],
//! [`Toast`], [`StatusItem`] and the views of an alert ([`DialogButton`], `AlertView`).
//!
//! Dialogs keep a pointer to their parent window. Each holds the parent's liveness: once the
//! parent is gone, `show`/`open` do nothing and a [`Toast`] is leaked instead of touching the
//! dead window.

use cxx::UniquePtr;

use crate::{Alive, Color, Container, Handle, Label, Point, Rect, Root, Window};

#[cxx::bridge(namespace = "cutefish_rs_dialogs")]
mod ffi {
    struct FilterData {
        name: String,
        patterns: Vec<String>,
        mime_types: Vec<String>,
    }
    struct ChoiceData {
        id: String,
        label: String,
        option_ids: Vec<String>,
        option_labels: Vec<String>,
        selected: String,
    }
    struct PairData {
        key: String,
        value: String,
    }

    extern "Rust" {
        type UnitCb;
        type StrCb;
        type AcceptedCb;
        fn call_unit(cb: &mut UnitCb);
        fn call_str(cb: &mut StrCb, s: &str);
        fn call_accepted(cb: &mut AcceptedCb, paths: Vec<String>, filter: &str);
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/dialogs_shim.h");

        #[namespace = "cutefish::ui"]
        type View = crate::ffi::View;
        #[namespace = "cutefish::ui"]
        type Window = crate::ffi::Window;
        #[namespace = "cutefish::ui"]
        type DialogWindow;
        #[namespace = "cutefish::ui"]
        type ConfirmDialog;
        #[namespace = "cutefish::ui"]
        type AboutDialog;
        #[namespace = "cutefish::ui"]
        type FileChooser;
        #[namespace = "cutefish::ui"]
        type Toast;
        #[namespace = "cutefish::ui"]
        type StatusItem;

        fn make_dialog_button(text: &str, primary: bool) -> UniquePtr<View>;
        fn make_alert_view() -> UniquePtr<View>;
        fn button_set_text(view: Pin<&mut View>, a1: &str);
        fn button_set_primary(view: Pin<&mut View>, a1: bool);
        fn button_set_destructive(view: Pin<&mut View>, a1: bool);
        fn button_text_width(view: &View) -> f64;
        fn button_on_clicked(view: Pin<&mut View>, a1: Box<UnitCb>);
        unsafe fn alert_title(view: Pin<&mut View>) -> *mut View;
        unsafe fn alert_text(view: Pin<&mut View>) -> *mut View;
        unsafe fn alert_cancel(view: Pin<&mut View>) -> *mut View;
        unsafe fn alert_confirm(view: Pin<&mut View>) -> *mut View;
        fn alert_set_text(view: Pin<&mut View>, a1: &str);
        fn alert_set_cancel_visible(view: Pin<&mut View>, a1: bool);
        fn alert_set_top_inset(view: Pin<&mut View>, a1: f64);
        fn make_dialog_window(parent: Pin<&mut Window>, title: &str, width: f64) -> UniquePtr<DialogWindow>;
        fn dialog_set_title(view: Pin<&mut DialogWindow>, a1: &str);
        fn dialog_set_content(view: Pin<&mut DialogWindow>, content: UniquePtr<View>);
        fn dialog_set_back_visible(view: Pin<&mut DialogWindow>, a1: bool);
        fn dialog_set_close_visible(view: Pin<&mut DialogWindow>, a1: bool);
        fn dialog_set_height(view: Pin<&mut DialogWindow>, a1: f64);
        fn dialog_set_edge_to_edge(view: Pin<&mut DialogWindow>, a1: bool);
        fn dialog_show(view: Pin<&mut DialogWindow>);
        fn dialog_close(view: Pin<&mut DialogWindow>);
        fn dialog_on_back(view: Pin<&mut DialogWindow>, a1: Box<UnitCb>);
        fn dialog_on_closed(view: Pin<&mut DialogWindow>, a1: Box<UnitCb>);
        fn make_confirm_dialog(parent: Pin<&mut Window>, title: &str, text: &str) -> UniquePtr<ConfirmDialog>;
        fn confirm_set_title(view: Pin<&mut ConfirmDialog>, a1: &str);
        fn confirm_set_text(view: Pin<&mut ConfirmDialog>, a1: &str);
        fn confirm_set_confirm_text(view: Pin<&mut ConfirmDialog>, a1: &str);
        fn confirm_set_cancel_text(view: Pin<&mut ConfirmDialog>, a1: &str);
        fn confirm_set_destructive(view: Pin<&mut ConfirmDialog>, a1: bool);
        fn confirm_set_cancel_visible(view: Pin<&mut ConfirmDialog>, a1: bool);
        fn confirm_show(view: Pin<&mut ConfirmDialog>);
        fn confirm_on_accepted(view: Pin<&mut ConfirmDialog>, a1: Box<UnitCb>);
        fn confirm_on_rejected(view: Pin<&mut ConfirmDialog>, a1: Box<UnitCb>);
        fn make_about_dialog(parent: Pin<&mut Window>) -> UniquePtr<AboutDialog>;
        fn about_set_name(view: Pin<&mut AboutDialog>, a1: &str);
        fn about_set_description(view: Pin<&mut AboutDialog>, a1: &str);
        fn about_set_icon_source(view: Pin<&mut AboutDialog>, a1: &str);
        fn about_set_link(view: Pin<&mut AboutDialog>, a1: &str);
        fn about_show(view: Pin<&mut AboutDialog>);
        fn about_close(view: Pin<&mut AboutDialog>);
        fn about_is_shown(view: &AboutDialog) -> bool;
        fn about_on_link_activated(view: Pin<&mut AboutDialog>, a1: Box<StrCb>);
        fn about_on_closed(view: Pin<&mut AboutDialog>, a1: Box<UnitCb>);
        fn make_file_chooser(parent: Pin<&mut Window>) -> UniquePtr<FileChooser>;
        fn make_file_chooser_detached() -> UniquePtr<FileChooser>;
        fn chooser_set_mode(view: Pin<&mut FileChooser>, mode: i32);
        fn chooser_set_title(view: Pin<&mut FileChooser>, a1: &str);
        fn chooser_set_accept_label(view: Pin<&mut FileChooser>, a1: &str);
        fn chooser_set_filters(view: Pin<&mut FileChooser>, filters: Vec<FilterData>);
        fn chooser_set_current_filter(view: Pin<&mut FileChooser>, a1: &str);
        fn chooser_set_choices(view: Pin<&mut FileChooser>, choices: Vec<ChoiceData>);
        fn chooser_set_current_folder(view: Pin<&mut FileChooser>, a1: &str);
        fn chooser_set_current_file(view: Pin<&mut FileChooser>, a1: &str);
        fn chooser_set_modal(view: Pin<&mut FileChooser>, a1: bool);
        fn chooser_open(view: Pin<&mut FileChooser>);
        fn chooser_close(view: Pin<&mut FileChooser>);
        fn chooser_is_open(view: &FileChooser) -> bool;
        fn chooser_chosen_options(view: &FileChooser) -> Vec<PairData>;
        fn chooser_on_accepted(view: Pin<&mut FileChooser>, a1: Box<AcceptedCb>);
        fn chooser_on_rejected(view: Pin<&mut FileChooser>, a1: Box<UnitCb>);
        fn filter_from_name_filter(name_filter: &str) -> FilterData;
        fn make_toast(window: Pin<&mut Window>) -> UniquePtr<Toast>;
        fn toast_show(view: Pin<&mut Toast>, message: &str, timeout_ms: i64, action_text: &str, action: Box<UnitCb>, has_action: bool);
        fn status_is_supported() -> bool;
        fn make_status_item() -> UniquePtr<StatusItem>;
        fn status_set_content(view: Pin<&mut StatusItem>, content: UniquePtr<View>);
        fn status_set_width(view: Pin<&mut StatusItem>, a1: f64);
        fn status_width(view: &StatusItem) -> f64;
        fn status_height(view: &StatusItem) -> f64;
        fn status_maximum_width(view: &StatusItem) -> f64;
        fn status_set_identifier(view: Pin<&mut StatusItem>, a1: &str);
        fn status_set_highlighted(view: Pin<&mut StatusItem>, a1: bool);
        fn status_is_highlighted(view: &StatusItem) -> bool;
        fn status_dark_appearance(view: &StatusItem) -> bool;
        fn status_foreground_color(view: &StatusItem) -> u32;
        fn status_screen_rect(view: &StatusItem) -> Vec<f64>;
        fn status_show(view: Pin<&mut StatusItem>);
        fn status_popup_placement(view: &StatusItem, gap: f64) -> Vec<f64>;
        fn status_on_configured(view: Pin<&mut StatusItem>, a1: Box<UnitCb>);
        fn status_on_appearance_changed(view: Pin<&mut StatusItem>, a1: Box<UnitCb>);
        fn status_on_highlight_changed(view: Pin<&mut StatusItem>, a1: Box<UnitCb>);
        fn status_on_screen_rect_changed(view: Pin<&mut StatusItem>, a1: Box<UnitCb>);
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
pub(crate) struct StrCb(Box<dyn FnMut(&str)>);
pub(crate) struct AcceptedCb(Box<dyn FnMut(Vec<String>, &str)>);

fn call_unit(cb: &mut UnitCb) {
    guard(|| (cb.0)())
}
fn call_str(cb: &mut StrCb, s: &str) {
    guard(|| (cb.0)(s))
}
fn call_accepted(cb: &mut AcceptedCb, paths: Vec<String>, filter: &str) {
    guard(|| (cb.0)(paths, filter))
}

fn unit(f: impl FnMut() + 'static) -> Box<UnitCb> {
    Box::new(UnitCb(Box::new(f)))
}
fn strcb(f: impl FnMut(&str) + 'static) -> Box<StrCb> {
    Box::new(StrCb(Box::new(f)))
}
fn rect(v: Vec<f64>) -> Rect {
    let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
    Rect::new(g(0), g(1), g(2), g(3))
}

/// A window-relative placement of a popup next to an anchor rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopupPlacement {
    pub anchor_rect: Rect,
    pub anchor: crate::PopupAnchor,
    pub gravity: crate::PopupAnchor,
    pub offset: Point,
    pub flip_x: bool,
    pub flip_y: bool,
    pub slide: bool,
    pub resize: bool,
}

fn anchor_from(v: f64) -> crate::PopupAnchor {
    use crate::PopupAnchor::*;
    match v as i32 {
        1 => Top,
        2 => Bottom,
        3 => Left,
        4 => Right,
        5 => TopLeft,
        6 => BottomLeft,
        7 => TopRight,
        8 => BottomRight,
        _ => Center,
    }
}

impl PopupPlacement {
    #[allow(dead_code)]
    pub(crate) fn from_vec(v: &[f64]) -> Option<PopupPlacement> {
        if v.len() < 12 {
            return None;
        }
        Some(PopupPlacement {
            anchor_rect: Rect::new(v[0], v[1], v[2], v[3]),
            anchor: anchor_from(v[4]),
            gravity: anchor_from(v[5]),
            offset: Point::new(v[6], v[7]),
            flip_x: v[8] != 0.0,
            flip_y: v[9] != 0.0,
            slide: v[10] != 0.0,
            resize: v[11] != 0.0,
        })
    }
}

// ---------------------------------------------------------------------------------------------
// Alert views
// ---------------------------------------------------------------------------------------------

/// The button of a dialog.
pub struct DialogButton;
/// The title, text and two buttons of an alert.
pub struct AlertView;

impl<K: Container> Handle<K> {
    pub fn dialog_button(&self, text: &str, primary: bool) -> Handle<DialogButton> {
        self.child(ffi::make_dialog_button(text, primary))
    }
    pub fn alert_view(&self) -> Handle<AlertView> {
        self.child(ffi::make_alert_view())
    }
}

impl Handle<DialogButton> {
    pub fn set_button_text(&self, text: &str) {
        self.with(|v| ffi::button_set_text(v, text));
    }
    pub fn set_primary(&self, primary: bool) {
        self.with(|v| ffi::button_set_primary(v, primary));
    }
    pub fn set_destructive(&self, destructive: bool) {
        self.with(|v| ffi::button_set_destructive(v, destructive));
    }
    pub fn text_width(&self) -> f64 {
        self.with(|v| ffi::button_text_width(&*v)).unwrap_or(0.0)
    }
    pub fn on_clicked(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::button_on_clicked(v, unit(f)));
    }
}

impl Handle<AlertView> {
    pub fn title(&self) -> Option<Handle<Label>> {
        let ptr = self.with(|v| unsafe { ffi::alert_title(v) })?;
        crate::handle_for(ptr, &self.alive)
    }
    pub fn text(&self) -> Option<Handle<Label>> {
        let ptr = self.with(|v| unsafe { ffi::alert_text(v) })?;
        crate::handle_for(ptr, &self.alive)
    }
    pub fn cancel_button(&self) -> Option<Handle<DialogButton>> {
        let ptr = self.with(|v| unsafe { ffi::alert_cancel(v) })?;
        crate::handle_for(ptr, &self.alive)
    }
    pub fn confirm_button(&self) -> Option<Handle<DialogButton>> {
        let ptr = self.with(|v| unsafe { ffi::alert_confirm(v) })?;
        crate::handle_for(ptr, &self.alive)
    }
    pub fn set_alert_text(&self, text: &str) {
        self.with(|v| ffi::alert_set_text(v, text));
    }
    pub fn set_cancel_visible(&self, visible: bool) {
        self.with(|v| ffi::alert_set_cancel_visible(v, visible));
    }
    pub fn set_top_inset(&self, inset: f64) {
        self.with(|v| ffi::alert_set_top_inset(v, inset));
    }
}

// ---------------------------------------------------------------------------------------------
// Dialogs
// ---------------------------------------------------------------------------------------------

/// A modal window with a header (title, optional back and close buttons) over the parent.
pub struct DialogWindow {
    inner: UniquePtr<ffi::DialogWindow>,
    alive: Alive,
    parent: Alive,
    content: Option<Alive>,
}

impl DialogWindow {
    pub fn new(parent: &mut Window, title: &str, width: f64) -> DialogWindow {
        let parent_alive = parent.alive.clone();
        DialogWindow {
            inner: ffi::make_dialog_window(parent.win(), title, width),
            alive: crate::AliveNode::new(),
            parent: parent_alive,
            content: None,
        }
    }
    pub fn set_title(&mut self, title: &str) {
        ffi::dialog_set_title(self.inner.pin_mut(), title);
    }
    /// Replaces the content; the old content's handles go dead.
    pub fn set_content<K>(&mut self, content: Root<K>) {
        if let Some(old) = self.content.replace(content.alive().clone()) {
            old.kill();
        }
        let view = content.adopt(&self.alive);
        ffi::dialog_set_content(self.inner.pin_mut(), view);
    }
    pub fn set_back_visible(&mut self, visible: bool) {
        ffi::dialog_set_back_visible(self.inner.pin_mut(), visible);
    }
    pub fn set_close_visible(&mut self, visible: bool) {
        ffi::dialog_set_close_visible(self.inner.pin_mut(), visible);
    }
    pub fn set_height(&mut self, height: f64) {
        ffi::dialog_set_height(self.inner.pin_mut(), height);
    }
    pub fn set_edge_to_edge(&mut self, edge_to_edge: bool) {
        ffi::dialog_set_edge_to_edge(self.inner.pin_mut(), edge_to_edge);
    }
    /// Does nothing once the parent window is gone.
    pub fn show(&mut self) {
        if self.parent.is_alive() {
            ffi::dialog_show(self.inner.pin_mut());
        }
    }
    pub fn close(&mut self) {
        ffi::dialog_close(self.inner.pin_mut());
    }
    pub fn on_back(&mut self, f: impl FnMut() + 'static) {
        ffi::dialog_on_back(self.inner.pin_mut(), unit(f));
    }
    pub fn on_closed(&mut self, f: impl FnMut() + 'static) {
        ffi::dialog_on_closed(self.inner.pin_mut(), unit(f));
    }
}

impl Drop for DialogWindow {
    fn drop(&mut self) {
        self.alive.kill();
    }
}

/// A question with a confirm and a cancel button.
pub struct ConfirmDialog {
    inner: UniquePtr<ffi::ConfirmDialog>,
    parent: Alive,
}

impl ConfirmDialog {
    pub fn new(parent: &mut Window, title: &str, text: &str) -> ConfirmDialog {
        let parent_alive = parent.alive.clone();
        ConfirmDialog { inner: ffi::make_confirm_dialog(parent.win(), title, text), parent: parent_alive }
    }
    pub fn set_title(&mut self, title: &str) {
        ffi::confirm_set_title(self.inner.pin_mut(), title);
    }
    pub fn set_text(&mut self, text: &str) {
        ffi::confirm_set_text(self.inner.pin_mut(), text);
    }
    pub fn set_confirm_text(&mut self, text: &str) {
        ffi::confirm_set_confirm_text(self.inner.pin_mut(), text);
    }
    pub fn set_cancel_text(&mut self, text: &str) {
        ffi::confirm_set_cancel_text(self.inner.pin_mut(), text);
    }
    /// The confirm button is drawn as a destructive action.
    pub fn set_destructive(&mut self, destructive: bool) {
        ffi::confirm_set_destructive(self.inner.pin_mut(), destructive);
    }
    pub fn set_cancel_visible(&mut self, visible: bool) {
        ffi::confirm_set_cancel_visible(self.inner.pin_mut(), visible);
    }
    /// Does nothing once the parent window is gone.
    pub fn show(&mut self) {
        if self.parent.is_alive() {
            ffi::confirm_show(self.inner.pin_mut());
        }
    }
    pub fn on_accepted(&mut self, f: impl FnMut() + 'static) {
        ffi::confirm_on_accepted(self.inner.pin_mut(), unit(f));
    }
    pub fn on_rejected(&mut self, f: impl FnMut() + 'static) {
        ffi::confirm_on_rejected(self.inner.pin_mut(), unit(f));
    }
}

/// The application's about box.
pub struct AboutDialog {
    inner: UniquePtr<ffi::AboutDialog>,
    parent: Alive,
}

impl AboutDialog {
    pub fn new(parent: &mut Window) -> AboutDialog {
        let parent_alive = parent.alive.clone();
        AboutDialog { inner: ffi::make_about_dialog(parent.win()), parent: parent_alive }
    }
    pub fn set_name(&mut self, name: &str) {
        ffi::about_set_name(self.inner.pin_mut(), name);
    }
    pub fn set_description(&mut self, description: &str) {
        ffi::about_set_description(self.inner.pin_mut(), description);
    }
    pub fn set_icon_source(&mut self, icon: &str) {
        ffi::about_set_icon_source(self.inner.pin_mut(), icon);
    }
    pub fn set_link(&mut self, link: &str) {
        ffi::about_set_link(self.inner.pin_mut(), link);
    }
    /// Does nothing once the parent window is gone.
    pub fn show(&mut self) {
        if self.parent.is_alive() {
            ffi::about_show(self.inner.pin_mut());
        }
    }
    pub fn close(&mut self) {
        ffi::about_close(self.inner.pin_mut());
    }
    pub fn is_shown(&self) -> bool {
        ffi::about_is_shown(&self.inner)
    }
    pub fn on_link_activated(&mut self, f: impl FnMut(&str) + 'static) {
        ffi::about_on_link_activated(self.inner.pin_mut(), strcb(f));
    }
    pub fn on_closed(&mut self, f: impl FnMut() + 'static) {
        ffi::about_on_closed(self.inner.pin_mut(), unit(f));
    }
}

// ---------------------------------------------------------------------------------------------
// File chooser
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileChooserMode {
    OpenFile = 0,
    OpenFiles = 1,
    OpenFolder = 2,
    SaveFile = 3,
}

/// A group of files in the chooser's filter list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileFilter {
    pub name: String,
    /// Glob patterns such as `*.png`.
    pub patterns: Vec<String>,
    pub mime_types: Vec<String>,
}

impl FileFilter {
    /// Reads the Qt style `Images (*.png *.jpg)`.
    pub fn from_name_filter(name_filter: &str) -> FileFilter {
        let d = ffi::filter_from_name_filter(name_filter);
        FileFilter { name: d.name, patterns: d.patterns, mime_types: d.mime_types }
    }
}

/// An extra option of the chooser (an encoding, say): one of `options` is selected.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileChoice {
    pub id: String,
    pub label: String,
    /// `(id, label)` pairs.
    pub options: Vec<(String, String)>,
    pub selected: String,
}

/// The desktop's file dialog (through the portal).
pub struct FileChooser {
    inner: UniquePtr<ffi::FileChooser>,
    parent: Option<Alive>,
}

impl FileChooser {
    /// A chooser belonging to `parent` (or to no window).
    pub fn new(parent: Option<&mut Window>) -> FileChooser {
        match parent {
            Some(w) => {
                let alive = w.alive.clone();
                FileChooser { inner: ffi::make_file_chooser(w.win()), parent: Some(alive) }
            }
            None => FileChooser { inner: ffi::make_file_chooser_detached(), parent: None },
        }
    }
    pub fn set_mode(&mut self, mode: FileChooserMode) {
        ffi::chooser_set_mode(self.inner.pin_mut(), mode as i32);
    }
    pub fn set_title(&mut self, title: &str) {
        ffi::chooser_set_title(self.inner.pin_mut(), title);
    }
    pub fn set_accept_label(&mut self, label: &str) {
        ffi::chooser_set_accept_label(self.inner.pin_mut(), label);
    }
    pub fn set_filters(&mut self, filters: &[FileFilter]) {
        let data = filters
            .iter()
            .map(|f| ffi::FilterData {
                name: f.name.clone(),
                patterns: f.patterns.clone(),
                mime_types: f.mime_types.clone(),
            })
            .collect();
        ffi::chooser_set_filters(self.inner.pin_mut(), data);
    }
    /// The name of the filter selected at first.
    pub fn set_current_filter(&mut self, name: &str) {
        ffi::chooser_set_current_filter(self.inner.pin_mut(), name);
    }
    pub fn set_choices(&mut self, choices: &[FileChoice]) {
        let data = choices
            .iter()
            .map(|c| ffi::ChoiceData {
                id: c.id.clone(),
                label: c.label.clone(),
                option_ids: c.options.iter().map(|o| o.0.clone()).collect(),
                option_labels: c.options.iter().map(|o| o.1.clone()).collect(),
                selected: c.selected.clone(),
            })
            .collect();
        ffi::chooser_set_choices(self.inner.pin_mut(), data);
    }
    pub fn set_current_folder(&mut self, path: &str) {
        ffi::chooser_set_current_folder(self.inner.pin_mut(), path);
    }
    /// The file name suggested for saving, or selected for opening.
    pub fn set_current_file(&mut self, path: &str) {
        ffi::chooser_set_current_file(self.inner.pin_mut(), path);
    }
    pub fn set_modal(&mut self, modal: bool) {
        ffi::chooser_set_modal(self.inner.pin_mut(), modal);
    }
    /// Does nothing once the parent window is gone.
    pub fn open(&mut self) {
        if self.parent.as_ref().map_or(true, |p| p.is_alive()) {
            ffi::chooser_open(self.inner.pin_mut());
        }
    }
    pub fn close(&mut self) {
        ffi::chooser_close(self.inner.pin_mut());
    }
    pub fn is_open(&self) -> bool {
        ffi::chooser_is_open(&self.inner)
    }
    /// The extra choices the user made, as `(id, selected option)` pairs.
    pub fn chosen_options(&self) -> Vec<(String, String)> {
        ffi::chooser_chosen_options(&self.inner).into_iter().map(|p| (p.key, p.value)).collect()
    }
    /// The user accepted: the chosen paths and the name of the filter in use.
    pub fn on_accepted(&mut self, f: impl FnMut(Vec<String>, &str) + 'static) {
        ffi::chooser_on_accepted(self.inner.pin_mut(), Box::new(AcceptedCb(Box::new(f))));
    }
    pub fn on_rejected(&mut self, f: impl FnMut() + 'static) {
        ffi::chooser_on_rejected(self.inner.pin_mut(), unit(f));
    }
}

// ---------------------------------------------------------------------------------------------
// Toast
// ---------------------------------------------------------------------------------------------

/// How long a toast stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastDuration {
    Short,
    Normal,
    Long,
    Millis(i64),
}

impl ToastDuration {
    fn millis(self) -> i64 {
        match self {
            ToastDuration::Short => 4000,
            ToastDuration::Normal => 7000,
            ToastDuration::Long => 12000,
            ToastDuration::Millis(m) => m,
        }
    }
}

/// A short message that appears over a window, optionally with an action.
pub struct Toast {
    inner: Option<UniquePtr<ffi::Toast>>,
    parent: Alive,
}

impl Toast {
    pub fn new(window: &mut Window) -> Toast {
        let parent = window.alive.clone();
        Toast { inner: Some(ffi::make_toast(window.win())), parent }
    }
    /// Shows `message`; `action` is a button with its label. Does nothing once the window is gone.
    pub fn show(&mut self, message: &str, duration: ToastDuration, action: Option<(&str, Box<dyn FnMut()>)>) {
        if !self.parent.is_alive() {
            return;
        }
        let Some(inner) = self.inner.as_mut() else { return };
        match action {
            Some((label, f)) => {
                ffi::toast_show(inner.pin_mut(), message, duration.millis(), label, Box::new(UnitCb(f)), true)
            }
            None => ffi::toast_show(inner.pin_mut(), message, duration.millis(), "", unit(|| {}), false),
        }
    }
}

impl Drop for Toast {
    fn drop(&mut self) {
        // The toolkit's destructor removes the toast from the window: if the window is gone that
        // would be a use after free, so the (small) object is leaked instead.
        if !self.parent.is_alive() {
            if let Some(inner) = self.inner.take() {
                std::mem::forget(inner);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Status item
// ---------------------------------------------------------------------------------------------

/// An entry of the system status area (tray) drawn by the compositor.
pub struct StatusItem {
    inner: UniquePtr<ffi::StatusItem>,
    alive: Alive,
    content: Option<Alive>,
}

impl StatusItem {
    /// Whether the compositor has a status area.
    pub fn is_supported() -> bool {
        ffi::status_is_supported()
    }
    pub fn new() -> StatusItem {
        StatusItem { inner: ffi::make_status_item(), alive: crate::AliveNode::new(), content: None }
    }
    /// Replaces the content; the old content's handles go dead.
    pub fn set_content<K>(&mut self, content: Root<K>) {
        if let Some(old) = self.content.replace(content.alive().clone()) {
            old.kill();
        }
        let view = content.adopt(&self.alive);
        ffi::status_set_content(self.inner.pin_mut(), view);
    }
    pub fn set_width(&mut self, width: f64) {
        ffi::status_set_width(self.inner.pin_mut(), width);
    }
    pub fn width(&self) -> f64 {
        ffi::status_width(&self.inner)
    }
    pub fn height(&self) -> f64 {
        ffi::status_height(&self.inner)
    }
    pub fn maximum_width(&self) -> f64 {
        ffi::status_maximum_width(&self.inner)
    }
    /// A stable name the compositor keeps the item's position under.
    pub fn set_identifier(&mut self, identifier: &str) {
        ffi::status_set_identifier(self.inner.pin_mut(), identifier);
    }
    pub fn set_highlighted(&mut self, highlighted: bool) {
        ffi::status_set_highlighted(self.inner.pin_mut(), highlighted);
    }
    pub fn is_highlighted(&self) -> bool {
        ffi::status_is_highlighted(&self.inner)
    }
    pub fn dark_appearance(&self) -> bool {
        ffi::status_dark_appearance(&self.inner)
    }
    /// The colour the bar wants text and icons drawn in.
    pub fn foreground_color(&self) -> Color {
        Color::from_argb(ffi::status_foreground_color(&self.inner))
    }
    pub fn screen_rect(&self) -> Rect {
        rect(ffi::status_screen_rect(&self.inner))
    }
    pub fn show(&mut self) {
        ffi::status_show(self.inner.pin_mut());
    }
    /// Where to put a popup (a menu) under the item, `gap` pixels away.
    pub fn popup_placement(&self, gap: f64) -> Option<PopupPlacement> {
        PopupPlacement::from_vec(&ffi::status_popup_placement(&self.inner, gap))
    }
    pub fn on_configured(&mut self, f: impl FnMut() + 'static) {
        ffi::status_on_configured(self.inner.pin_mut(), unit(f));
    }
    pub fn on_appearance_changed(&mut self, f: impl FnMut() + 'static) {
        ffi::status_on_appearance_changed(self.inner.pin_mut(), unit(f));
    }
    pub fn on_highlight_changed(&mut self, f: impl FnMut() + 'static) {
        ffi::status_on_highlight_changed(self.inner.pin_mut(), unit(f));
    }
    pub fn on_screen_rect_changed(&mut self, f: impl FnMut() + 'static) {
        ffi::status_on_screen_rect_changed(self.inner.pin_mut(), unit(f));
    }
}

impl Default for StatusItem {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for StatusItem {
    fn drop(&mut self) {
        self.alive.kill();
    }
}
