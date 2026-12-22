//! Custom views: implement [`CustomView`] to draw with a [`Painter`] and handle input yourself.

use std::cell::RefCell;
use std::rc::Rc;

use cxx::UniquePtr;

use crate::{Container, FocusReason, Handle, Painter, Point, Rect, Root, Size, TextPurpose};

#[cxx::bridge(namespace = "cutefish_rs_custom")]
pub(crate) mod ffi {
    struct PointerData {
        x: f64,
        y: f64,
        device: i32,
        button: i32,
        modifiers: u32,
        click_count: i32,
    }
    struct KeyData {
        key: u32,
        keycode: u32,
        text: String,
        modifiers: u32,
        repeat: bool,
    }
    struct ScrollData {
        delta_x: f64,
        delta_y: f64,
        value120_x: i32,
        value120_y: i32,
        precise: bool,
        stop: bool,
        modifiers: u32,
        time: u32,
    }
    struct GestureData {
        kind: i32,
        fingers: u32,
        delta_x: f64,
        delta_y: f64,
        scale: f64,
        rotation: f64,
        cancelled: bool,
        modifiers: u32,
        time: u32,
    }
    struct DragData {
        x: f64,
        y: f64,
        modifiers: u32,
    }
    struct TextStateData {
        surrounding_text: String,
        cursor: usize,
        anchor: usize,
        rect_x: f64,
        rect_y: f64,
        rect_width: f64,
        rect_height: f64,
        purpose: i32,
        hints: u32,
    }
    struct TextEventData {
        delete_before: u32,
        delete_after: u32,
        commit: String,
        preedit: String,
        preedit_cursor_begin: i32,
        preedit_cursor_end: i32,
    }

    extern "Rust" {
        type ViewImpl;
        type DropDataCb;
        fn call_drop_data(cb: &mut DropDataCb, data: Vec<u8>);

        fn view_size_hint(v: &mut ViewImpl) -> Vec<f64>;
        fn view_height_for_width(v: &mut ViewImpl, width: f64) -> Vec<f64>;
        fn view_visual_rect(v: &mut ViewImpl) -> Vec<f64>;
        fn view_pointer_enter(v: &mut ViewImpl);
        fn view_pointer_leave(v: &mut ViewImpl);
        fn view_pointer_press(v: &mut ViewImpl, e: PointerData);
        fn view_pointer_move(v: &mut ViewImpl, e: PointerData);
        fn view_pointer_release(v: &mut ViewImpl, e: PointerData);
        fn view_hover_changed(v: &mut ViewImpl);
        fn view_hover_move(v: &mut ViewImpl, e: PointerData);
        fn view_enabled_changed(v: &mut ViewImpl);
        fn view_focus_in(v: &mut ViewImpl, reason: i32);
        fn view_focus_out(v: &mut ViewImpl);
        fn view_key_press(v: &mut ViewImpl, e: KeyData) -> bool;
        fn view_key_release(v: &mut ViewImpl, e: KeyData) -> bool;
        fn view_scroll(v: &mut ViewImpl, e: ScrollData) -> bool;
        fn view_text_input_state(v: &mut ViewImpl) -> TextStateData;
        fn view_text_input(v: &mut ViewImpl, e: TextEventData);
        fn view_can_drop(v: &mut ViewImpl, offer: &DropOffer) -> bool;
        fn view_drag_enter(v: &mut ViewImpl, e: DragData, offer: &DropOffer);
        fn view_drag_update(v: &mut ViewImpl, e: DragData, offer: &DropOffer) -> u32;
        fn view_drag_leave(v: &mut ViewImpl);
        fn view_drop(v: &mut ViewImpl, e: DragData, offer: &DropOffer) -> u32;
        fn view_gesture(v: &mut ViewImpl, e: GestureData) -> bool;
        fn view_layout(v: &mut ViewImpl);
        fn view_children_laid_out(v: &mut ViewImpl);
        fn view_paint(v: &mut ViewImpl, painter: Pin<&mut Painter>);
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/custom_shim.h");

        #[namespace = "cutefish::ui"]
        type View = crate::ffi::View;
        #[namespace = "cutefish::ui"]
        type Painter = crate::painter::ffi::Painter;
        #[namespace = "cutefish::ui"]
        type DropOffer;

        fn make_custom_view(imp: Box<ViewImpl>) -> UniquePtr<View>;
        fn custom_set_accepts_pointer(view: Pin<&mut View>, v: bool);
        fn custom_set_accepts_focus(view: Pin<&mut View>, v: bool);
        fn custom_set_accepts_text_input(view: Pin<&mut View>, v: bool);
        fn custom_update_text_input(view: Pin<&mut View>);

        fn offer_mime_types(offer: &DropOffer) -> Vec<String>;
        fn offer_source_actions(offer: &DropOffer) -> u32;
        fn offer_action(offer: &DropOffer) -> u32;
        fn offer_read(offer: &DropOffer, mime_type: &str, done: Box<DropDataCb>);
    }
}

use std::pin::Pin;

fn guard<R>(f: impl FnOnce() -> R) -> R {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => {
            eprintln!("cutefish-toolkit: a callback panicked; aborting");
            std::process::abort();
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Events
// ---------------------------------------------------------------------------------------------

/// What pointed: a mouse is never told apart from a touchpad on Wayland.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerDevice {
    Mouse,
    TouchPad,
    TouchScreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

/// A pointer event, in the view's own coordinates.
#[derive(Clone, Copy, Debug)]
pub struct PointerEvent {
    pub position: Point,
    pub device: PointerDevice,
    pub button: PointerButton,
    /// A mask of the [`modifiers`](crate::modifiers).
    pub modifiers: u32,
    /// 2 for the second press of a double click, and so on.
    pub click_count: i32,
}

impl From<ffi::PointerData> for PointerEvent {
    fn from(d: ffi::PointerData) -> Self {
        PointerEvent {
            position: Point::new(d.x, d.y),
            device: match d.device {
                0 => PointerDevice::Mouse,
                2 => PointerDevice::TouchScreen,
                _ => PointerDevice::TouchPad,
            },
            button: match d.button {
                1 => PointerButton::Right,
                2 => PointerButton::Middle,
                3 => PointerButton::Back,
                4 => PointerButton::Forward,
                _ => PointerButton::Left,
            },
            modifiers: d.modifiers,
            click_count: d.click_count,
        }
    }
}

#[derive(Clone, Debug)]
pub struct KeyEvent {
    /// An xkb keysym.
    pub key: u32,
    /// The evdev code of the physical key; 0 when none.
    pub keycode: u32,
    /// The UTF-8 text the key produces; empty for keys that produce none.
    pub text: String,
    pub modifiers: u32,
    pub repeat: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct ScrollEvent {
    /// Logical pixels, positive down and right.
    pub delta_x: f64,
    pub delta_y: f64,
    /// Wheel clicks in 120ths; zero for touchpads.
    pub value120_x: i32,
    pub value120_y: i32,
    pub precise: bool,
    /// The fingers lifted; kinetic scrolling takes over here.
    pub stop: bool,
    pub modifiers: u32,
    pub time: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GestureKind {
    SwipeBegin,
    SwipeUpdate,
    SwipeEnd,
    PinchBegin,
    PinchUpdate,
    PinchEnd,
    HoldBegin,
    HoldEnd,
}

/// A touchpad gesture.
#[derive(Clone, Copy, Debug)]
pub struct GestureEvent {
    pub kind: GestureKind,
    pub fingers: u32,
    pub delta: Point,
    /// Pinch: the distance between the fingers against the begin's.
    pub scale: f64,
    /// Pinch: degrees clockwise since the last update.
    pub rotation: f64,
    pub cancelled: bool,
    pub modifiers: u32,
    pub time: u32,
}

/// Content hints for the input method (text-input-v3's values), as a mask.
pub mod text_hint {
    pub const NONE: u32 = 0;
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

/// A text view's state as the input method sees it.
#[derive(Clone, Debug)]
pub struct TextInputState {
    /// The text around the cursor.
    pub surrounding_text: String,
    /// UTF-8 byte offsets into `surrounding_text`.
    pub cursor: usize,
    pub anchor: usize,
    /// Where the cursor is, in window coordinates.
    pub cursor_rect: Rect,
    pub purpose: TextPurpose,
    /// A mask of [`text_hint`]s.
    pub hints: u32,
}

impl Default for TextInputState {
    fn default() -> Self {
        TextInputState {
            surrounding_text: String::new(),
            cursor: 0,
            anchor: 0,
            cursor_rect: Rect::default(),
            purpose: TextPurpose::Normal,
            hints: text_hint::NONE,
        }
    }
}

/// What an input method sends: delete around the cursor, insert `commit`, then show `preedit`.
#[derive(Clone, Debug, Default)]
pub struct TextInputEvent {
    pub delete_before: u32,
    pub delete_after: u32,
    pub commit: String,
    pub preedit: String,
    /// UTF-8 bytes into the preedit; negative hides the cursor.
    pub preedit_cursor_begin: i32,
    pub preedit_cursor_end: i32,
}

/// A drag over a view: where, and the keys held.
#[derive(Clone, Copy, Debug)]
pub struct DragEvent {
    pub position: Point,
    pub modifiers: u32,
}

impl From<ffi::DragData> for DragEvent {
    fn from(d: ffi::DragData) -> Self {
        DragEvent { position: Point::new(d.x, d.y), modifiers: d.modifiers }
    }
}

/// What a drag carries. Only valid inside the call that gave it.
pub struct DropOffer<'a> {
    offer: &'a ffi::DropOffer,
}

pub(crate) struct DropDataCb(Option<Box<dyn FnOnce(Vec<u8>)>>);

fn call_drop_data(cb: &mut DropDataCb, data: Vec<u8>) {
    if let Some(f) = cb.0.take() {
        guard(|| f(data));
    }
}

impl<'a> DropOffer<'a> {
    pub fn mime_types(&self) -> Vec<String> {
        ffi::offer_mime_types(self.offer)
    }
    pub fn has_mime_type(&self, mime_type: &str) -> bool {
        self.mime_types().iter().any(|m| m == mime_type)
    }
    /// The [`drop_action`](crate::drop_action)s the source allows.
    pub fn source_actions(&self) -> u32 {
        ffi::offer_source_actions(self.offer)
    }
    /// The action the compositor picked, once the drop happens.
    pub fn action(&self) -> u32 {
        ffi::offer_action(self.offer)
    }
    /// Reads the data in one of the formats. `done` runs later, on the UI thread; the bytes are
    /// empty when the source failed. Do this from `drop`; the offer is gone afterwards.
    pub fn read(&self, mime_type: &str, done: impl FnOnce(Vec<u8>) + 'static) {
        ffi::offer_read(self.offer, mime_type, Box::new(DropDataCb(Some(Box::new(done)))));
    }
}

// ---------------------------------------------------------------------------------------------
// The trait
// ---------------------------------------------------------------------------------------------

/// A view you draw and drive yourself. Every method has a default that does nothing, so
/// implement what you need. `me` is the view's own handle: ask it to repaint or re-layout.
///
/// While one of these methods runs, the same view's other methods are not re-entered; calls the
/// toolkit makes meanwhile get the defaults.
#[allow(unused_variables)]
pub trait CustomView: 'static {
    fn size_hint(&mut self, me: &Handle<Custom>) -> Size {
        Size::default()
    }
    /// The height wanted at a width; `None` is the size hint's height.
    fn height_for_width(&mut self, me: &Handle<Custom>, width: f64) -> Option<f64> {
        None
    }
    /// What the view paints into, if it is not its own rectangle (a shadow, say); `None` for its
    /// own rectangle.
    fn visual_rect(&mut self, me: &Handle<Custom>) -> Option<Rect> {
        None
    }
    fn paint(&mut self, me: &Handle<Custom>, painter: &mut Painter) {}
    /// The view got its size and position; place anything you keep in layout here.
    fn layout(&mut self, me: &Handle<Custom>) {}
    fn children_laid_out(&mut self, me: &Handle<Custom>) {}

    fn pointer_enter(&mut self, me: &Handle<Custom>) {}
    fn pointer_leave(&mut self, me: &Handle<Custom>) {}
    fn pointer_press(&mut self, me: &Handle<Custom>, e: &PointerEvent) {}
    fn pointer_move(&mut self, me: &Handle<Custom>, e: &PointerEvent) {}
    fn pointer_release(&mut self, me: &Handle<Custom>, e: &PointerEvent) {}
    fn hover_changed(&mut self, me: &Handle<Custom>) {}
    fn hover_move(&mut self, me: &Handle<Custom>, e: &PointerEvent) {}
    fn enabled_changed(&mut self, me: &Handle<Custom>) {}
    fn focus_in(&mut self, me: &Handle<Custom>, reason: FocusReason) {}
    fn focus_out(&mut self, me: &Handle<Custom>) {}
    /// Return `true` when the key was used.
    fn key_press(&mut self, me: &Handle<Custom>, e: &KeyEvent) -> bool {
        false
    }
    fn key_release(&mut self, me: &Handle<Custom>, e: &KeyEvent) -> bool {
        false
    }
    fn scroll(&mut self, me: &Handle<Custom>, e: &ScrollEvent) -> bool {
        false
    }
    fn gesture(&mut self, me: &Handle<Custom>, e: &GestureEvent) -> bool {
        false
    }

    /// Needs [`Handle::set_accepts_text_input`]; call [`Handle::update_text_input`] when it changes.
    fn text_input_state(&mut self, me: &Handle<Custom>) -> TextInputState {
        TextInputState::default()
    }
    fn text_input(&mut self, me: &Handle<Custom>, e: &TextInputEvent) {}

    fn can_drop(&mut self, me: &Handle<Custom>, offer: &DropOffer) -> bool {
        false
    }
    fn drag_enter(&mut self, me: &Handle<Custom>, e: &DragEvent, offer: &DropOffer) {}
    /// The [`drop_action`](crate::drop_action) accepted; 0 refuses.
    fn drag_update(&mut self, me: &Handle<Custom>, e: &DragEvent, offer: &DropOffer) -> u32 {
        0
    }
    fn drag_leave(&mut self, me: &Handle<Custom>) {}
    fn drop(&mut self, me: &Handle<Custom>, e: &DragEvent, offer: &DropOffer) -> u32 {
        0
    }
}

/// Marker for a [`CustomView`]'s handle.
pub struct Custom;

pub(crate) struct ViewImpl {
    view: RefCell<Box<dyn CustomView>>,
    me: Rc<RefCell<Option<Handle<Custom>>>>,
}

impl ViewImpl {
    fn run<R: Default>(&self, f: impl FnOnce(&mut dyn CustomView, &Handle<Custom>) -> R) -> R {
        guard(|| {
            let Some(me) = self.me.borrow().clone() else { return R::default() };
            let Ok(mut v) = self.view.try_borrow_mut() else { return R::default() };
            f(&mut **v, &me)
        })
    }
}

fn pair(a: f64, b: f64) -> Vec<f64> {
    vec![a, b]
}

fn view_size_hint(v: &mut ViewImpl) -> Vec<f64> {
    let s = v.run(|c, me| Some(c.size_hint(me)));
    s.map(|s| pair(s.width, s.height)).unwrap_or_default()
}
fn view_height_for_width(v: &mut ViewImpl, width: f64) -> Vec<f64> {
    v.run(|c, me| c.height_for_width(me, width)).map(|h| vec![h]).unwrap_or_default()
}
fn view_visual_rect(v: &mut ViewImpl) -> Vec<f64> {
    v.run(|c, me| c.visual_rect(me)).map(|r| vec![r.x, r.y, r.width, r.height]).unwrap_or_default()
}
fn view_pointer_enter(v: &mut ViewImpl) {
    v.run(|c, me| c.pointer_enter(me))
}
fn view_pointer_leave(v: &mut ViewImpl) {
    v.run(|c, me| c.pointer_leave(me))
}
fn view_pointer_press(v: &mut ViewImpl, e: ffi::PointerData) {
    v.run(|c, me| c.pointer_press(me, &e.into()))
}
fn view_pointer_move(v: &mut ViewImpl, e: ffi::PointerData) {
    v.run(|c, me| c.pointer_move(me, &e.into()))
}
fn view_pointer_release(v: &mut ViewImpl, e: ffi::PointerData) {
    v.run(|c, me| c.pointer_release(me, &e.into()))
}
fn view_hover_changed(v: &mut ViewImpl) {
    v.run(|c, me| c.hover_changed(me))
}
fn view_hover_move(v: &mut ViewImpl, e: ffi::PointerData) {
    v.run(|c, me| c.hover_move(me, &e.into()))
}
fn view_enabled_changed(v: &mut ViewImpl) {
    v.run(|c, me| c.enabled_changed(me))
}
fn view_focus_in(v: &mut ViewImpl, reason: i32) {
    let reason = match reason {
        0 => FocusReason::Mouse,
        1 => FocusReason::Keyboard,
        _ => FocusReason::Other,
    };
    v.run(|c, me| c.focus_in(me, reason))
}
fn view_focus_out(v: &mut ViewImpl) {
    v.run(|c, me| c.focus_out(me))
}
fn key_event(d: ffi::KeyData) -> KeyEvent {
    KeyEvent { key: d.key, keycode: d.keycode, text: d.text, modifiers: d.modifiers, repeat: d.repeat }
}
fn view_key_press(v: &mut ViewImpl, e: ffi::KeyData) -> bool {
    v.run(|c, me| c.key_press(me, &key_event(e)))
}
fn view_key_release(v: &mut ViewImpl, e: ffi::KeyData) -> bool {
    v.run(|c, me| c.key_release(me, &key_event(e)))
}
fn view_scroll(v: &mut ViewImpl, e: ffi::ScrollData) -> bool {
    let e = ScrollEvent {
        delta_x: e.delta_x,
        delta_y: e.delta_y,
        value120_x: e.value120_x,
        value120_y: e.value120_y,
        precise: e.precise,
        stop: e.stop,
        modifiers: e.modifiers,
        time: e.time,
    };
    v.run(|c, me| c.scroll(me, &e))
}
fn view_gesture(v: &mut ViewImpl, e: ffi::GestureData) -> bool {
    let kind = match e.kind {
        1 => GestureKind::SwipeUpdate,
        2 => GestureKind::SwipeEnd,
        3 => GestureKind::PinchBegin,
        4 => GestureKind::PinchUpdate,
        5 => GestureKind::PinchEnd,
        6 => GestureKind::HoldBegin,
        7 => GestureKind::HoldEnd,
        _ => GestureKind::SwipeBegin,
    };
    let e = GestureEvent {
        kind,
        fingers: e.fingers,
        delta: Point::new(e.delta_x, e.delta_y),
        scale: e.scale,
        rotation: e.rotation,
        cancelled: e.cancelled,
        modifiers: e.modifiers,
        time: e.time,
    };
    v.run(|c, me| c.gesture(me, &e))
}
fn view_text_input_state(v: &mut ViewImpl) -> ffi::TextStateData {
    let s = v.run(|c, me| Some(c.text_input_state(me))).unwrap_or_default();
    ffi::TextStateData {
        surrounding_text: s.surrounding_text,
        cursor: s.cursor,
        anchor: s.anchor,
        rect_x: s.cursor_rect.x,
        rect_y: s.cursor_rect.y,
        rect_width: s.cursor_rect.width,
        rect_height: s.cursor_rect.height,
        purpose: s.purpose as i32,
        hints: s.hints,
    }
}
fn view_text_input(v: &mut ViewImpl, e: ffi::TextEventData) {
    let e = TextInputEvent {
        delete_before: e.delete_before,
        delete_after: e.delete_after,
        commit: e.commit,
        preedit: e.preedit,
        preedit_cursor_begin: e.preedit_cursor_begin,
        preedit_cursor_end: e.preedit_cursor_end,
    };
    v.run(|c, me| c.text_input(me, &e))
}
fn view_can_drop(v: &mut ViewImpl, offer: &ffi::DropOffer) -> bool {
    v.run(|c, me| c.can_drop(me, &DropOffer { offer }))
}
fn view_drag_enter(v: &mut ViewImpl, e: ffi::DragData, offer: &ffi::DropOffer) {
    v.run(|c, me| c.drag_enter(me, &e.into(), &DropOffer { offer }))
}
fn view_drag_update(v: &mut ViewImpl, e: ffi::DragData, offer: &ffi::DropOffer) -> u32 {
    v.run(|c, me| c.drag_update(me, &e.into(), &DropOffer { offer }))
}
fn view_drag_leave(v: &mut ViewImpl) {
    v.run(|c, me| c.drag_leave(me))
}
fn view_drop(v: &mut ViewImpl, e: ffi::DragData, offer: &ffi::DropOffer) -> u32 {
    v.run(|c, me| c.drop(me, &e.into(), &DropOffer { offer }))
}
fn view_layout(v: &mut ViewImpl) {
    v.run(|c, me| c.layout(me))
}
fn view_children_laid_out(v: &mut ViewImpl) {
    v.run(|c, me| c.children_laid_out(me))
}
fn view_paint(v: &mut ViewImpl, painter: Pin<&mut crate::painter::ffi::Painter>) {
    let mut p = Painter::new(painter);
    v.run(|c, me| c.paint(me, &mut p))
}

// ---------------------------------------------------------------------------------------------
// Construction
// ---------------------------------------------------------------------------------------------

impl Custom {
    /// A view driven by `view`. Add it to a container with [`Handle::add`].
    #[allow(clippy::new_ret_no_self)]
    pub fn new(view: impl CustomView) -> Root<Custom> {
        let me = Rc::new(RefCell::new(None));
        let imp = ViewImpl { view: RefCell::new(Box::new(view)), me: me.clone() };
        let root = Root::from_view(ffi::make_custom_view(Box::new(imp)));
        *me.borrow_mut() = Some((*root).clone());
        root
    }
}

impl Handle<Custom> {
    /// Whether the view takes pointer events (and so hover, press, scroll). Off by default.
    pub fn set_accepts_pointer(&self, on: bool) {
        self.with(|v| ffi::custom_set_accepts_pointer(v, on));
    }
    /// Whether the view can take the keyboard focus. Off by default.
    pub fn set_accepts_focus(&self, on: bool) {
        self.with(|v| ffi::custom_set_accepts_focus(v, on));
    }
    /// Whether the view takes text from an input method. Off by default.
    pub fn set_accepts_text_input(&self, on: bool) {
        self.with(|v| ffi::custom_set_accepts_text_input(v, on));
    }
    /// Tell the input method that [`CustomView::text_input_state`] changed.
    pub fn update_text_input(&self) {
        self.with(|v| ffi::custom_update_text_input(v));
    }
}

#[allow(dead_code)]
fn _assert_container<K: Container>() {}
#[allow(dead_code)]
fn _unused(_: UniquePtr<ffi::View>) {}
