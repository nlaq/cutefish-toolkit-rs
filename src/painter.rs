//! Drawing: [`Path`], gradients, the [`Painter`] a custom view paints with, and
//! [`AnimatedImage`].

use std::pin::Pin;

use cxx::UniquePtr;

use crate::{Alive, Color, Image, Point, Rect, Window};

#[cxx::bridge(namespace = "cutefish_rs_painter")]
pub(crate) mod ffi {
    extern "Rust" {
        type UnitCb;
        type AnimBoolCb;
        fn call_unit(cb: &mut UnitCb);
        fn call_bool(cb: &mut AnimBoolCb, v: bool);
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/painter_shim.h");

        #[namespace = "cutefish::ui"]
        type Window = crate::ffi::Window;
        #[namespace = "cutefish::ui"]
        type Image = crate::images::ffi::Image;
        #[namespace = "cutefish::ui"]
        type Path;
        #[namespace = "cutefish::ui"]
        type Painter;
        #[namespace = "cutefish::ui"]
        type AnimatedImage;

        fn path_new() -> UniquePtr<Path>;
        fn path_clone(view: &Path) -> UniquePtr<Path>;
        fn path_move_to(view: Pin<&mut Path>, x: f64, y: f64);
        fn path_line_to(view: Pin<&mut Path>, x: f64, y: f64);
        fn path_quad_to(view: Pin<&mut Path>, cx: f64, cy: f64, x: f64, y: f64);
        fn path_cubic_to(view: Pin<&mut Path>, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64);
        fn path_close(view: Pin<&mut Path>);
        fn path_arc_to(view: Pin<&mut Path>, x: f64, y: f64, w: f64, h: f64, start_angle: f64, sweep: f64);
        fn path_add_rect(view: Pin<&mut Path>, x: f64, y: f64, w: f64, h: f64);
        fn path_add_rounded_rect(view: Pin<&mut Path>, x: f64, y: f64, w: f64, h: f64, rx: f64, ry: f64);
        fn path_add_ellipse(view: Pin<&mut Path>, x: f64, y: f64, w: f64, h: f64);
        fn path_add_polygon(view: Pin<&mut Path>, points: &[f64], close: bool);
        fn path_add_path(view: Pin<&mut Path>, other: &Path);
        fn path_fill_rule(view: &Path) -> i32;
        fn path_set_fill_rule(view: Pin<&mut Path>, rule: i32);
        fn path_is_empty(view: &Path) -> bool;
        fn path_clear(view: Pin<&mut Path>);
        fn path_bounding_rect(view: &Path) -> Vec<f64>;
        fn path_control_point_rect(view: &Path) -> Vec<f64>;
        fn path_contains(view: &Path, x: f64, y: f64) -> bool;
        fn path_elements(view: &Path) -> Vec<f64>;
        fn path_translate(view: Pin<&mut Path>, dx: f64, dy: f64);
        fn path_translated(view: &Path, dx: f64, dy: f64) -> UniquePtr<Path>;
        fn path_transformed(view: &Path, m11: f64, m12: f64, m21: f64, m22: f64, dx: f64, dy: f64) -> UniquePtr<Path>;
        fn path_to_subpath_polygons(view: &Path, tolerance: f64) -> Vec<f64>;
        fn path_united(view: &Path, a1: &Path) -> UniquePtr<Path>;
        fn path_intersected(view: &Path, a1: &Path) -> UniquePtr<Path>;
        fn path_subtracted(view: &Path, a1: &Path) -> UniquePtr<Path>;
        fn path_stroked(view: &Path, width: f64, cap: i32, join: i32, miter_limit: f64) -> UniquePtr<Path>;
        fn path_equals(view: &Path, a1: &Path) -> bool;
        fn window_set_body_shape(view: Pin<&mut Window>, a1: &Path);
        fn window_set_background_blur_shape(view: Pin<&mut Window>, a1: &Path);
        fn window_set_subsurface_blur_shape(view: Pin<&mut Window>, a1: &Path);
        fn painter_scale(view: &Painter) -> f64;
        fn painter_save(view: Pin<&mut Painter>);
        fn painter_restore(view: Pin<&mut Painter>);
        fn painter_translate(view: Pin<&mut Painter>, x: f64, y: f64);
        fn painter_rotate(view: Pin<&mut Painter>, degrees: f64, cx: f64, cy: f64);
        fn painter_offset(view: &Painter) -> Vec<f64>;
        fn painter_multiply_opacity(view: Pin<&mut Painter>, a1: f64);
        fn painter_opacity(view: &Painter) -> f64;
        fn painter_clip(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64);
        fn painter_clip_bounds(view: &Painter) -> Vec<f64>;
        fn painter_clip_rects(view: &Painter) -> Vec<f64>;
        fn painter_clip_rounded_rect(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, radius: f64, corners: i32);
        fn painter_to_device(view: &Painter, logical: f64) -> i32;
        fn painter_device_rect(view: &Painter, x: f64, y: f64, w: f64, h: f64) -> Vec<i32>;
        fn painter_border_width(view: &Painter, logical: f64) -> i32;
        fn painter_snapped_rect(view: &Painter, x: f64, y: f64, w: f64, h: f64) -> Vec<i32>;
        fn painter_fill_rect(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, argb: u32);
        fn painter_draw_rounded_rect(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, radius: f64, inset: f64, corners: i32, fill: u32, border_width: f64, border: u32);
        fn painter_fill_rounded_rect(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, radius: f64, argb: u32, corners: i32);
        fn painter_fill_rounded_rect_gradient(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, radius: f64, line: &[f64], positions: &[f64], colors: &[u32], corners: i32);
        fn painter_draw_smooth_rectangle(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, radius: f64, fill: u32, border_width: f64, border: u32);
        fn painter_fill_device_rounded_rect(view: Pin<&mut Painter>, x: i32, y: i32, w: i32, h: i32, radius_px: f64, argb: u32);
        fn painter_stroke_device_rounded_rect(view: Pin<&mut Painter>, x: i32, y: i32, w: i32, h: i32, radius_px: f64, argb: u32, width_px: f64);
        fn painter_stroke_rounded_rect(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, radius: f64, argb: u32, width_px: i32, corners: i32);
        fn painter_fill_ellipse(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, argb: u32);
        fn painter_draw_shadow(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, radius: f64, sigma: f64, argb: u32, ox: f64, oy: f64);
        fn painter_draw_outer_shadow(view: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, radius: f64, corners: i32, sigma: f64, argb: u32, ox: f64, oy: f64);
        fn painter_draw_horizontal_line(view: Pin<&mut Painter>, x: f64, y: f64, width: f64, argb: u32, width_px: i32);
        fn painter_draw_vertical_line(view: Pin<&mut Painter>, x: f64, y: f64, height: f64, argb: u32, width_px: i32);
        fn painter_draw_line(view: Pin<&mut Painter>, x1: f64, y1: f64, x2: f64, y2: f64, argb: u32, width_px: f64);
        fn painter_draw_image(view: Pin<&mut Painter>, a1: &Image, x: f64, y: f64, w: f64, h: f64);
        fn painter_fill_path(view: Pin<&mut Painter>, a1: &Path, argb: u32);
        fn painter_fill_path_gradient(view: Pin<&mut Painter>, a1: &Path, line: &[f64], positions: &[f64], colors: &[u32]);
        fn painter_stroke_path(view: Pin<&mut Painter>, a1: &Path, argb: u32, width: f64, cap: i32, join: i32);
        fn painter_draw_svg(view: Pin<&mut Painter>, file: &str, x: f64, y: f64, w: f64, h: f64, has_tint: bool, tint: u32);
        fn make_animated_image(view: Pin<&mut Window>) -> UniquePtr<AnimatedImage>;
        fn animated_load(view: Pin<&mut AnimatedImage>, path: &str);
        fn animated_is_loaded(view: &AnimatedImage) -> bool;
        fn animated_size(view: &AnimatedImage) -> Vec<i32>;
        fn animated_frame_count(view: &AnimatedImage) -> i32;
        fn animated_current_frame(view: &AnimatedImage) -> i32;
        fn animated_loop_count(view: &AnimatedImage) -> i32;
        fn animated_set_playing(view: Pin<&mut AnimatedImage>, a1: bool);
        fn animated_is_playing(view: &AnimatedImage) -> bool;
        fn animated_jump_to_frame(view: Pin<&mut AnimatedImage>, a1: i32);
        fn animated_draw(view: &AnimatedImage, a1: Pin<&mut Painter>, x: f64, y: f64, w: f64, h: f64, smooth: bool);
        fn animated_on_loaded(view: Pin<&mut AnimatedImage>, a1: Box<AnimBoolCb>);
        fn animated_on_frame_changed(view: Pin<&mut AnimatedImage>, a1: Box<UnitCb>);
    }
}

pub(crate) struct UnitCb(Box<dyn FnMut()>);
pub(crate) struct AnimBoolCb(Box<dyn FnMut(bool)>);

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
fn call_bool(cb: &mut AnimBoolCb, v: bool) {
    guard(|| (cb.0)(v))
}

fn rect_of(v: Vec<f64>) -> Rect {
    let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
    Rect::new(g(0), g(1), g(2), g(3))
}

macro_rules! plain_enum {
    ($(#[$m:meta])* $name:ident { $($(#[$vm:meta])* $v:ident = $n:expr),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($(#[$vm])* $v = $n),* }
    };
}

plain_enum!(
    /// The shape of rounded corners.
    Corners {
        /// Circular arcs.
        Circular = 0,
        /// The smooth continuous curve of the compositor's window corners.
        Continuous = 1,
    }
);
plain_enum!(LineCap { Butt = 0, Round = 1, Square = 2 });
plain_enum!(LineJoin { Miter = 0, Round = 1, Bevel = 2 });
plain_enum!(
    /// Which areas of a self-overlapping path are inside.
    FillRule { Winding = 0, EvenOdd = 1 }
);

/// Colours along a line, in the same logical coordinates as what is filled.
#[derive(Clone, Debug, PartialEq)]
pub struct LinearGradient {
    pub start: Point,
    pub end: Point,
    /// `(position from 0 to 1, colour)`, in increasing order.
    pub stops: Vec<(f64, Color)>,
}

impl LinearGradient {
    /// From `top` at the rect's top to `bottom` at its bottom.
    pub fn vertical(rect: Rect, top: Color, bottom: Color) -> LinearGradient {
        LinearGradient {
            start: Point::new(rect.x, rect.y),
            end: Point::new(rect.x, rect.y + rect.height),
            stops: vec![(0.0, top), (1.0, bottom)],
        }
    }
    fn parts(&self) -> ([f64; 4], Vec<f64>, Vec<u32>) {
        (
            [self.start.x, self.start.y, self.end.x, self.end.y],
            self.stops.iter().map(|s| s.0).collect(),
            self.stops.iter().map(|s| s.1.argb()).collect(),
        )
    }
}

// ---------------------------------------------------------------------------------------------
// Path
// ---------------------------------------------------------------------------------------------

/// What one element of a path is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathElementKind {
    MoveTo,
    LineTo,
    /// The first control point of a cubic curve; two `CurveToData` follow.
    CurveTo,
    CurveToData,
}

/// A path element with its point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathElement {
    pub kind: PathElementKind,
    pub point: Point,
}

/// Lines and curves, to fill, stroke or clip with.
pub struct Path {
    pub(crate) inner: UniquePtr<ffi::Path>,
}

impl Path {
    pub fn new() -> Path {
        Path { inner: ffi::path_new() }
    }
    pub(crate) fn wrap(inner: UniquePtr<ffi::Path>) -> Path {
        Path { inner }
    }
    pub fn move_to(&mut self, x: f64, y: f64) -> &mut Self {
        ffi::path_move_to(self.inner.pin_mut(), x, y);
        self
    }
    pub fn line_to(&mut self, x: f64, y: f64) -> &mut Self {
        ffi::path_line_to(self.inner.pin_mut(), x, y);
        self
    }
    pub fn quad_to(&mut self, control: Point, end: Point) -> &mut Self {
        ffi::path_quad_to(self.inner.pin_mut(), control.x, control.y, end.x, end.y);
        self
    }
    pub fn cubic_to(&mut self, control1: Point, control2: Point, end: Point) -> &mut Self {
        ffi::path_cubic_to(self.inner.pin_mut(), control1.x, control1.y, control2.x, control2.y, end.x, end.y);
        self
    }
    /// Closes the current sub-path.
    pub fn close(&mut self) -> &mut Self {
        ffi::path_close(self.inner.pin_mut());
        self
    }
    /// An arc of the ellipse in `rect`, from `start_angle` for `sweep` degrees.
    pub fn arc_to(&mut self, rect: Rect, start_angle: f64, sweep: f64) -> &mut Self {
        ffi::path_arc_to(self.inner.pin_mut(), rect.x, rect.y, rect.width, rect.height, start_angle, sweep);
        self
    }
    pub fn add_rect(&mut self, rect: Rect) -> &mut Self {
        ffi::path_add_rect(self.inner.pin_mut(), rect.x, rect.y, rect.width, rect.height);
        self
    }
    pub fn add_rounded_rect(&mut self, rect: Rect, rx: f64, ry: f64) -> &mut Self {
        ffi::path_add_rounded_rect(self.inner.pin_mut(), rect.x, rect.y, rect.width, rect.height, rx, ry);
        self
    }
    pub fn add_ellipse(&mut self, rect: Rect) -> &mut Self {
        ffi::path_add_ellipse(self.inner.pin_mut(), rect.x, rect.y, rect.width, rect.height);
        self
    }
    pub fn add_polygon(&mut self, points: &[Point], close: bool) -> &mut Self {
        let flat: Vec<f64> = points.iter().flat_map(|p| [p.x, p.y]).collect();
        ffi::path_add_polygon(self.inner.pin_mut(), &flat, close);
        self
    }
    pub fn add_path(&mut self, other: &Path) -> &mut Self {
        ffi::path_add_path(self.inner.pin_mut(), &other.inner);
        self
    }
    pub fn fill_rule(&self) -> FillRule {
        if ffi::path_fill_rule(&self.inner) == 1 { FillRule::EvenOdd } else { FillRule::Winding }
    }
    pub fn set_fill_rule(&mut self, rule: FillRule) {
        ffi::path_set_fill_rule(self.inner.pin_mut(), rule as i32);
    }
    pub fn is_empty(&self) -> bool {
        ffi::path_is_empty(&self.inner)
    }
    pub fn clear(&mut self) {
        ffi::path_clear(self.inner.pin_mut());
    }
    pub fn bounding_rect(&self) -> Rect {
        rect_of(ffi::path_bounding_rect(&self.inner))
    }
    /// The bounds of all points, control points included.
    pub fn control_point_rect(&self) -> Rect {
        rect_of(ffi::path_control_point_rect(&self.inner))
    }
    pub fn contains(&self, point: Point) -> bool {
        ffi::path_contains(&self.inner, point.x, point.y)
    }
    pub fn elements(&self) -> Vec<PathElement> {
        ffi::path_elements(&self.inner)
            .chunks_exact(3)
            .map(|c| PathElement {
                kind: match c[0] as i32 {
                    0 => PathElementKind::MoveTo,
                    1 => PathElementKind::LineTo,
                    2 => PathElementKind::CurveTo,
                    _ => PathElementKind::CurveToData,
                },
                point: Point::new(c[1], c[2]),
            })
            .collect()
    }
    pub fn translate(&mut self, dx: f64, dy: f64) {
        ffi::path_translate(self.inner.pin_mut(), dx, dy);
    }
    pub fn translated(&self, dx: f64, dy: f64) -> Path {
        Path::wrap(ffi::path_translated(&self.inner, dx, dy))
    }
    /// Applies the affine transform `x' = m11 x + m21 y + dx`, `y' = m12 x + m22 y + dy`.
    pub fn transformed(&self, m11: f64, m12: f64, m21: f64, m22: f64, dx: f64, dy: f64) -> Path {
        Path::wrap(ffi::path_transformed(&self.inner, m11, m12, m21, m22, dx, dy))
    }
    /// Each sub-path as a polygon, curves flattened to within `tolerance`.
    pub fn to_subpath_polygons(&self, tolerance: f64) -> Vec<Vec<Point>> {
        let flat = ffi::path_to_subpath_polygons(&self.inner, tolerance);
        let mut out = Vec::new();
        let mut i = 0;
        while i < flat.len() {
            let n = flat[i] as usize;
            i += 1;
            let end = (i + 2 * n).min(flat.len());
            out.push(flat[i..end].chunks_exact(2).map(|c| Point::new(c[0], c[1])).collect());
            i = end;
        }
        out
    }
    pub fn united(&self, other: &Path) -> Path {
        Path::wrap(ffi::path_united(&self.inner, &other.inner))
    }
    pub fn intersected(&self, other: &Path) -> Path {
        Path::wrap(ffi::path_intersected(&self.inner, &other.inner))
    }
    pub fn subtracted(&self, other: &Path) -> Path {
        Path::wrap(ffi::path_subtracted(&self.inner, &other.inner))
    }
    /// The outline of the path as a path to fill.
    pub fn stroked(&self, width: f64, cap: LineCap, join: LineJoin, miter_limit: f64) -> Path {
        Path::wrap(ffi::path_stroked(&self.inner, width, cap as i32, join as i32, miter_limit))
    }
}

impl Default for Path {
    fn default() -> Self {
        Path::new()
    }
}

impl Clone for Path {
    fn clone(&self) -> Path {
        Path::wrap(ffi::path_clone(&self.inner))
    }
}

impl PartialEq for Path {
    fn eq(&self, other: &Path) -> bool {
        ffi::path_equals(&self.inner, &other.inner)
    }
}

impl Window {
    /// The window's body outline (for the shadow and compositor effects) as a path.
    pub fn set_body_shape(&mut self, path: &Path) {
        ffi::window_set_body_shape(self.win(), &path.inner);
    }
    /// Blur behind an arbitrary shape instead of a rounded rectangle.
    pub fn set_background_blur_shape(&mut self, path: &Path) {
        ffi::window_set_background_blur_shape(self.win(), &path.inner);
    }
    pub fn set_subsurface_blur_shape(&mut self, path: &Path) {
        ffi::window_set_subsurface_blur_shape(self.win(), &path.inner);
    }
}

// ---------------------------------------------------------------------------------------------
// Painter
// ---------------------------------------------------------------------------------------------

/// Draws into a view during its `paint`. Everything is in the view's logical coordinates, with
/// the origin at its top left corner. It only exists for the duration of the paint call.
pub struct Painter<'a> {
    p: Pin<&'a mut ffi::Painter>,
}

impl<'a> Painter<'a> {
    pub(crate) fn new(p: Pin<&'a mut ffi::Painter>) -> Painter<'a> {
        Painter { p }
    }

    pub(crate) fn raw(&mut self) -> Pin<&mut ffi::Painter> {
        self.p.as_mut()
    }

    /// Device pixels per logical pixel.
    pub fn scale(&self) -> f64 {
        ffi::painter_scale(&self.p)
    }
    /// Remembers the offset and opacity (and clip) until [`restore`](Self::restore).
    pub fn save(&mut self) {
        ffi::painter_save(self.p.as_mut());
    }
    pub fn restore(&mut self) {
        ffi::painter_restore(self.p.as_mut());
    }
    pub fn translate(&mut self, offset: Point) {
        ffi::painter_translate(self.p.as_mut(), offset.x, offset.y);
    }
    pub fn rotate(&mut self, degrees: f64, centre: Point) {
        ffi::painter_rotate(self.p.as_mut(), degrees, centre.x, centre.y);
    }
    pub fn offset(&self) -> Point {
        let v = ffi::painter_offset(&self.p);
        Point::new(v[0], v[1])
    }
    /// Multiplies what is drawn from now on by `opacity`.
    pub fn multiply_opacity(&mut self, opacity: f64) {
        ffi::painter_multiply_opacity(self.p.as_mut(), opacity);
    }
    pub fn opacity(&self) -> f64 {
        ffi::painter_opacity(&self.p)
    }
    pub fn clip(&mut self, rect: Rect) {
        ffi::painter_clip(self.p.as_mut(), rect.x, rect.y, rect.width, rect.height);
    }
    pub fn clip_bounds(&self) -> Rect {
        rect_of(ffi::painter_clip_bounds(&self.p))
    }
    pub fn clip_rects(&self) -> Vec<Rect> {
        ffi::painter_clip_rects(&self.p).chunks_exact(4).map(|c| Rect::new(c[0], c[1], c[2], c[3])).collect()
    }
    pub fn clip_rounded_rect(&mut self, rect: Rect, radius: f64, corners: Corners) {
        ffi::painter_clip_rounded_rect(self.p.as_mut(), rect.x, rect.y, rect.width, rect.height, radius, corners as i32);
    }
    /// Logical length to whole device pixels.
    pub fn to_device(&self, logical: f64) -> i32 {
        ffi::painter_to_device(&self.p, logical)
    }
    /// A rect in whole device pixels `(x, y, width, height)`.
    pub fn device_rect(&self, rect: Rect) -> (i32, i32, i32, i32) {
        let v = ffi::painter_device_rect(&self.p, rect.x, rect.y, rect.width, rect.height);
        (v[0], v[1], v[2], v[3])
    }
    /// A border width in device pixels, at least 1.
    pub fn border_width(&self, logical: f64) -> i32 {
        ffi::painter_border_width(&self.p, logical)
    }
    pub fn snapped_rect(&self, rect: Rect) -> (i32, i32, i32, i32) {
        let v = ffi::painter_snapped_rect(&self.p, rect.x, rect.y, rect.width, rect.height);
        (v[0], v[1], v[2], v[3])
    }
    pub fn fill_rect(&mut self, rect: Rect, color: Color) {
        ffi::painter_fill_rect(self.p.as_mut(), rect.x, rect.y, rect.width, rect.height, color.argb());
    }
    /// Fill and border in one go; `inset` shrinks the shape.
    pub fn draw_rounded_rect(&mut self, rect: Rect, radius: f64, inset: f64, corners: Corners, fill: Color, border_width: f64, border: Color) {
        ffi::painter_draw_rounded_rect(
            self.p.as_mut(),
            rect.x, rect.y, rect.width, rect.height,
            radius, inset, corners as i32, fill.argb(), border_width, border.argb(),
        );
    }
    pub fn fill_rounded_rect(&mut self, rect: Rect, radius: f64, color: Color, corners: Corners) {
        ffi::painter_fill_rounded_rect(self.p.as_mut(), rect.x, rect.y, rect.width, rect.height, radius, color.argb(), corners as i32);
    }
    pub fn fill_rounded_rect_gradient(&mut self, rect: Rect, radius: f64, gradient: &LinearGradient, corners: Corners) {
        let (line, positions, colors) = gradient.parts();
        ffi::painter_fill_rounded_rect_gradient(
            self.p.as_mut(),
            rect.x, rect.y, rect.width, rect.height,
            radius, &line, &positions, &colors, corners as i32,
        );
    }
    /// A rounded rectangle with the continuous "squircle" corner.
    pub fn draw_smooth_rectangle(&mut self, rect: Rect, radius: f64, fill: Color, border_width: f64, border: Color) {
        ffi::painter_draw_smooth_rectangle(
            self.p.as_mut(),
            rect.x, rect.y, rect.width, rect.height,
            radius, fill.argb(), border_width, border.argb(),
        );
    }
    /// In device pixels: `(x, y, width, height)`.
    pub fn fill_device_rounded_rect(&mut self, rect: (i32, i32, i32, i32), radius_px: f64, color: Color) {
        ffi::painter_fill_device_rounded_rect(self.p.as_mut(), rect.0, rect.1, rect.2, rect.3, radius_px, color.argb());
    }
    pub fn stroke_device_rounded_rect(&mut self, rect: (i32, i32, i32, i32), radius_px: f64, color: Color, width_px: f64) {
        ffi::painter_stroke_device_rounded_rect(self.p.as_mut(), rect.0, rect.1, rect.2, rect.3, radius_px, color.argb(), width_px);
    }
    pub fn stroke_rounded_rect(&mut self, rect: Rect, radius: f64, color: Color, width_px: i32, corners: Corners) {
        ffi::painter_stroke_rounded_rect(
            self.p.as_mut(),
            rect.x, rect.y, rect.width, rect.height,
            radius, color.argb(), width_px, corners as i32,
        );
    }
    pub fn fill_ellipse(&mut self, rect: Rect, color: Color) {
        ffi::painter_fill_ellipse(self.p.as_mut(), rect.x, rect.y, rect.width, rect.height, color.argb());
    }
    /// How far a shadow of blur `sigma` reaches beyond its shape.
    pub fn shadow_reach(sigma: f64) -> f64 {
        3.0 * sigma
    }
    pub fn draw_shadow(&mut self, rect: Rect, radius: f64, sigma: f64, color: Color, offset: Point) {
        ffi::painter_draw_shadow(
            self.p.as_mut(),
            rect.x, rect.y, rect.width, rect.height,
            radius, sigma, color.argb(), offset.x, offset.y,
        );
    }
    /// A shadow that is only drawn outside the shape.
    pub fn draw_outer_shadow(&mut self, rect: Rect, radius: f64, corners: Corners, sigma: f64, color: Color, offset: Point) {
        ffi::painter_draw_outer_shadow(
            self.p.as_mut(),
            rect.x, rect.y, rect.width, rect.height,
            radius, corners as i32, sigma, color.argb(), offset.x, offset.y,
        );
    }
    pub fn draw_horizontal_line(&mut self, x: f64, y: f64, width: f64, color: Color, width_px: i32) {
        ffi::painter_draw_horizontal_line(self.p.as_mut(), x, y, width, color.argb(), width_px);
    }
    pub fn draw_vertical_line(&mut self, x: f64, y: f64, height: f64, color: Color, width_px: i32) {
        ffi::painter_draw_vertical_line(self.p.as_mut(), x, y, height, color.argb(), width_px);
    }
    pub fn draw_line(&mut self, from: Point, to: Point, color: Color, width_px: f64) {
        ffi::painter_draw_line(self.p.as_mut(), from.x, from.y, to.x, to.y, color.argb(), width_px);
    }
    /// Draws `image` scaled into `rect`.
    pub fn draw_image(&mut self, image: &Image, rect: Rect) {
        ffi::painter_draw_image(self.p.as_mut(), image.as_ffi(), rect.x, rect.y, rect.width, rect.height);
    }
    pub fn fill_path(&mut self, path: &Path, color: Color) {
        ffi::painter_fill_path(self.p.as_mut(), &path.inner, color.argb());
    }
    pub fn fill_path_gradient(&mut self, path: &Path, gradient: &LinearGradient) {
        let (line, positions, colors) = gradient.parts();
        ffi::painter_fill_path_gradient(self.p.as_mut(), &path.inner, &line, &positions, &colors);
    }
    pub fn stroke_path(&mut self, path: &Path, color: Color, width: f64, cap: LineCap, join: LineJoin) {
        ffi::painter_stroke_path(self.p.as_mut(), &path.inner, color.argb(), width, cap as i32, join as i32);
    }
    /// Draws an SVG file into `rect`, optionally recoloured.
    pub fn draw_svg(&mut self, file: &str, rect: Rect, tint: Option<Color>) {
        ffi::painter_draw_svg(
            self.p.as_mut(),
            file,
            rect.x, rect.y, rect.width, rect.height,
            tint.is_some(), tint.map_or(0, |c| c.argb()),
        );
    }
}

// ---------------------------------------------------------------------------------------------
// AnimatedImage
// ---------------------------------------------------------------------------------------------

/// A GIF or other animation, played by the toolkit and drawn with a [`Painter`].
pub struct AnimatedImage {
    inner: Option<UniquePtr<ffi::AnimatedImage>>,
    parent: Alive,
}

impl AnimatedImage {
    pub fn new(window: &mut Window) -> AnimatedImage {
        let parent = window.alive.clone();
        AnimatedImage { inner: Some(ffi::make_animated_image(window.win())), parent }
    }
    fn a(&mut self) -> Option<Pin<&mut ffi::AnimatedImage>> {
        if !self.parent.is_alive() {
            return None;
        }
        self.inner.as_mut().map(|i| i.pin_mut())
    }
    /// Loads in the background; see [`on_loaded`](Self::on_loaded).
    pub fn load(&mut self, path: &str) {
        if let Some(a) = self.a() {
            ffi::animated_load(a, path);
        }
    }
    pub fn is_loaded(&mut self) -> bool {
        self.a().map_or(false, |a| ffi::animated_is_loaded(&*a))
    }
    pub fn size(&mut self) -> (i32, i32) {
        self.a().map_or((0, 0), |a| {
            let v = ffi::animated_size(&*a);
            (v[0], v[1])
        })
    }
    pub fn frame_count(&mut self) -> i32 {
        self.a().map_or(0, |a| ffi::animated_frame_count(&*a))
    }
    pub fn current_frame(&mut self) -> i32 {
        self.a().map_or(0, |a| ffi::animated_current_frame(&*a))
    }
    /// How often the animation repeats; 0 is forever.
    pub fn loop_count(&mut self) -> i32 {
        self.a().map_or(0, |a| ffi::animated_loop_count(&*a))
    }
    pub fn set_playing(&mut self, playing: bool) {
        if let Some(a) = self.a() {
            ffi::animated_set_playing(a, playing);
        }
    }
    pub fn is_playing(&mut self) -> bool {
        self.a().map_or(false, |a| ffi::animated_is_playing(&*a))
    }
    pub fn jump_to_frame(&mut self, frame: i32) {
        if let Some(a) = self.a() {
            ffi::animated_jump_to_frame(a, frame);
        }
    }
    /// Draws the current frame into `rect`.
    pub fn draw(&mut self, painter: &mut Painter<'_>, rect: Rect, smooth: bool) {
        if let Some(a) = self.a() {
            ffi::animated_draw(&*a, painter.p.as_mut(), rect.x, rect.y, rect.width, rect.height, smooth);
        }
    }
    /// Loading finished: `true` when it worked.
    pub fn on_loaded(&mut self, f: impl FnMut(bool) + 'static) {
        if let Some(a) = self.a() {
            ffi::animated_on_loaded(a, Box::new(AnimBoolCb(Box::new(f))));
        }
    }
    /// A new frame is current: ask the view to repaint.
    pub fn on_frame_changed(&mut self, f: impl FnMut() + 'static) {
        if let Some(a) = self.a() {
            ffi::animated_on_frame_changed(a, Box::new(UnitCb(Box::new(f))));
        }
    }
}

impl Drop for AnimatedImage {
    fn drop(&mut self) {
        // Its destructor reaches into the window; when the window is gone it is leaked instead.
        if !self.parent.is_alive() {
            if let Some(inner) = self.inner.take() {
                std::mem::forget(inner);
            }
        }
    }
}
