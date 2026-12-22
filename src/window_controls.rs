//! The close, minimize and maximize controls at a window's start, for custom headers and for
//! frames drawn outside a toolkit window.

use crate::{Bitmap, BitmapFormat, Color, Painter, Rect};

#[cxx::bridge(namespace = "cutefish_rs_window_controls")]
pub(crate) mod ffi {
    struct ControlState {
        artwork: String,
        colored: bool,
        dark: bool,
        active: bool,
        enabled: bool,
        hovered: bool,
        pressed: bool,
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/window_controls_shim.h");

        #[namespace = "cutefish::ui"]
        type Painter = crate::painter::ffi::Painter;
        #[namespace = "cutefish::ui"]
        type Bitmap = crate::images::ffi::Bitmap;

        fn controls_paint(p: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, state: &ControlState);
        fn controls_visual_rect(x: f64, y: f64, w: f64, h: f64, state: &ControlState) -> Vec<f64>;
        fn controls_ink_color(dark: bool, strong: bool) -> u32;
        fn controls_paint_group_plate(p: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, dark: bool);
        fn controls_render(state: &ControlState, scale: f64, format: i32) -> UniquePtr<Bitmap>;
    }
}

/// Which control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    Close,
    Minimize,
    Maximize,
    Restore,
    /// A dialog's only control.
    DialogClose,
}

impl ControlKind {
    fn name(self) -> &'static str {
        match self {
            ControlKind::Close => "close",
            ControlKind::Minimize => "minimize",
            ControlKind::Maximize => "maximize",
            ControlKind::Restore => "restore",
            ControlKind::DialogClose => "dialog-close",
        }
    }
}

/// How one control looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlState {
    pub kind: ControlKind,
    /// A small coloured dot (red, yellow or green) instead of a plate, its glyph only under the
    /// pointer; never for [`ControlKind::DialogClose`].
    pub colored: bool,
    /// The header's mode.
    pub dark: bool,
    pub active: bool,
    pub enabled: bool,
    /// The pointer over the control, or, when `colored`, over the row it sits in.
    pub hovered: bool,
    pub pressed: bool,
}

impl ControlState {
    pub fn new(kind: ControlKind) -> ControlState {
        ControlState { kind, colored: false, dark: false, active: true, enabled: true, hovered: false, pressed: false }
    }
    fn data(&self) -> ffi::ControlState {
        ffi::ControlState {
            artwork: self.kind.name().to_string(),
            colored: self.colored,
            dark: self.dark,
            active: self.active,
            enabled: self.enabled,
            hovered: self.hovered,
            pressed: self.pressed,
        }
    }
}

/// Logical pixels: a control's square.
pub const CONTROL_SIZE: f64 = 22.0;
pub const CONTROL_SPACING: f64 = 6.0;
pub const CONTROL_COLORED_SPACING: f64 = 1.0;
/// Room around a control's square for a plate's shadow.
pub const CONTROL_SHADOW_MARGIN: f64 = 5.0;
/// A dialog's lone close control sits this far from the top and the start.
pub const DIALOG_CLOSE_INSET: f64 = 10.0;
pub const DIALOG_HEADER_HEIGHT: f64 = 2.0 * DIALOG_CLOSE_INSET + CONTROL_SIZE;

/// Paints a control into `bounds`.
pub fn paint_control(painter: &mut Painter, bounds: Rect, state: &ControlState) {
    ffi::controls_paint(painter.raw(), bounds.x, bounds.y, bounds.width, bounds.height, &state.data());
}

/// What [`paint_control`] may cover for a control in `bounds`: a plate's shadow reaches past them.
pub fn control_visual_rect(bounds: Rect, state: &ControlState) -> Rect {
    let v = ffi::controls_visual_rect(bounds.x, bounds.y, bounds.width, bounds.height, &state.data());
    Rect::new(v[0], v[1], v[2], v[3])
}

/// The plates' glyph colour; `strong` while the window is active or the pointer is on the control.
pub fn control_ink_color(dark: bool, strong: bool) -> Color {
    Color::from_argb(ffi::controls_ink_color(dark, strong))
}

/// One plate across `bounds`, round at its ends, for buttons that share it.
pub fn paint_group_plate(painter: &mut Painter, bounds: Rect, dark: bool) {
    ffi::controls_paint_group_plate(painter.raw(), bounds.x, bounds.y, bounds.width, bounds.height, dark);
}

/// A control rendered on its own with [`CONTROL_SHADOW_MARGIN`] all round, into a bitmap of
/// `round((CONTROL_SIZE + 2 * CONTROL_SHADOW_MARGIN) * scale)` pixels.
pub fn render_control(state: &ControlState, scale: f64, format: BitmapFormat) -> Option<Bitmap> {
    Bitmap::wrap(ffi::controls_render(&state.data(), scale, format as i32))
}
