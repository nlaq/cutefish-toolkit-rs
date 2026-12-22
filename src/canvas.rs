//! [`Canvas2D`]: free-form drawing much as a web canvas does it, for views that draw their own
//! content, such as charts or documents.

use std::marker::PhantomData;
use std::os::fd::{IntoRawFd, OwnedFd, RawFd};

use cxx::UniquePtr;

use crate::{Bitmap, Color, LineCap, LineJoin, Painter, Path, Point, Rect, TextLayout};

#[cxx::bridge(namespace = "cutefish_rs_canvas")]
pub(crate) mod ffi {
    struct PlaneData {
        fd: i32,
        offset: u32,
        stride: u32,
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/canvas_shim.h");

        #[namespace = "cutefish::ui"]
        type Painter = crate::painter::ffi::Painter;
        #[namespace = "cutefish::ui"]
        type Bitmap = crate::images::ffi::Bitmap;
        #[namespace = "cutefish::ui"]
        type Path = crate::painter::ffi::Path;
        #[namespace = "cutefish::ui"]
        type TextLayout = crate::text::ffi::TextLayout;
        #[namespace = "cutefish::ui"]
        type RetainedBitmap;
        #[namespace = "cutefish::ui"]
        type DmaBufImage;
        #[namespace = "cutefish::ui"]
        type Canvas2D;

        fn retained_new(b: &Bitmap) -> UniquePtr<RetainedBitmap>;
        fn retained_clone(r: &RetainedBitmap) -> UniquePtr<RetainedBitmap>;
        fn retained_width(r: &RetainedBitmap) -> i32;
        fn retained_height(r: &RetainedBitmap) -> i32;
        fn retained_byte_count(r: &RetainedBitmap) -> usize;
        fn retained_update(r: Pin<&mut RetainedBitmap>, b: &Bitmap, x: i32, y: i32, w: i32, h: i32);

        fn dmabuf_new(width: i32, height: i32, fourcc: u32, modifier: u64, planes: &[PlaneData]) -> UniquePtr<DmaBufImage>;
        fn dmabuf_clone(i: &DmaBufImage) -> UniquePtr<DmaBufImage>;
        fn dmabuf_width(i: &DmaBufImage) -> i32;
        fn dmabuf_height(i: &DmaBufImage) -> i32;
        fn dmabuf_set_ready_fence(i: Pin<&mut DmaBufImage>, fd: i32);

        fn canvas_over_painter(p: Pin<&mut Painter>) -> UniquePtr<Canvas2D>;
        fn canvas_over_bitmap(b: Pin<&mut Bitmap>) -> UniquePtr<Canvas2D>;
        fn canvas_save(c: Pin<&mut Canvas2D>);
        fn canvas_restore(c: Pin<&mut Canvas2D>);
        fn canvas_transform(c: &Canvas2D) -> Vec<f64>;
        fn canvas_set_transform(c: Pin<&mut Canvas2D>, m11: f64, m12: f64, m21: f64, m22: f64, dx: f64, dy: f64);
        fn canvas_concat(c: Pin<&mut Canvas2D>, m11: f64, m12: f64, m21: f64, m22: f64, dx: f64, dy: f64);
        fn canvas_translate(c: Pin<&mut Canvas2D>, dx: f64, dy: f64);
        fn canvas_scale(c: Pin<&mut Canvas2D>, sx: f64, sy: f64);
        fn canvas_rotate(c: Pin<&mut Canvas2D>, radians: f64);
        fn canvas_device_scale(c: &Canvas2D) -> f64;
        fn canvas_clip_to_rect(c: Pin<&mut Canvas2D>, x: f64, y: f64, w: f64, h: f64);
        fn canvas_clip_to_path(c: Pin<&mut Canvas2D>, p: &Path);
        fn canvas_clip_to_bitmap(c: Pin<&mut Canvas2D>, b: &Bitmap, x: f64, y: f64, w: f64, h: f64, mirrored: bool);
        fn canvas_clip_to_retained(c: Pin<&mut Canvas2D>, b: &RetainedBitmap, x: f64, y: f64, w: f64, h: f64, mirrored: bool);
        fn canvas_clip_bounds(c: &Canvas2D) -> Vec<f64>;
        fn canvas_set_global_alpha(c: Pin<&mut Canvas2D>, alpha: f64);
        fn canvas_global_alpha(c: &Canvas2D) -> f64;
        fn canvas_set_composite(c: Pin<&mut Canvas2D>, composite: i32);
        fn canvas_set_antialias(c: Pin<&mut Canvas2D>, antialias: bool);
        fn canvas_set_image_smoothing(c: Pin<&mut Canvas2D>, smoothing: i32);
        fn canvas_set_fill_color(c: Pin<&mut Canvas2D>, r: f64, g: f64, b: f64, a: f64);
        fn canvas_set_stroke_color(c: Pin<&mut Canvas2D>, r: f64, g: f64, b: f64, a: f64);
        fn canvas_fill_color(c: &Canvas2D) -> Vec<f64>;
        fn canvas_stroke_color(c: &Canvas2D) -> Vec<f64>;
        fn canvas_set_line_width(c: Pin<&mut Canvas2D>, width: f64);
        fn canvas_line_width(c: &Canvas2D) -> f64;
        fn canvas_set_line_cap(c: Pin<&mut Canvas2D>, cap: i32);
        fn canvas_set_line_join(c: Pin<&mut Canvas2D>, join: i32);
        fn canvas_set_miter_limit(c: Pin<&mut Canvas2D>, limit: f64);
        fn canvas_set_line_dash(c: Pin<&mut Canvas2D>, lengths: &[f64], offset: f64);
        #[allow(clippy::too_many_arguments)]
        fn canvas_set_shadow(c: Pin<&mut Canvas2D>, dx: f64, dy: f64, blur: f64, r: f64, g: f64, b: f64, a: f64);
        fn canvas_fill_path(c: Pin<&mut Canvas2D>, p: &Path);
        fn canvas_stroke_path(c: Pin<&mut Canvas2D>, p: &Path);
        fn canvas_fill_rect(c: Pin<&mut Canvas2D>, x: f64, y: f64, w: f64, h: f64);
        fn canvas_stroke_rect(c: Pin<&mut Canvas2D>, x: f64, y: f64, w: f64, h: f64);
        fn canvas_clear_rect(c: Pin<&mut Canvas2D>, x: f64, y: f64, w: f64, h: f64);
        #[allow(clippy::too_many_arguments)]
        fn canvas_fill_linear_gradient(
            c: Pin<&mut Canvas2D>,
            stops: &[f64],
            sx: f64,
            sy: f64,
            ex: f64,
            ey: f64,
            pad_start: bool,
            pad_end: bool,
        );
        #[allow(clippy::too_many_arguments)]
        fn canvas_fill_radial_gradient(
            c: Pin<&mut Canvas2D>,
            stops: &[f64],
            sx: f64,
            sy: f64,
            sr: f64,
            ex: f64,
            ey: f64,
            er: f64,
            pad_start: bool,
            pad_end: bool,
        );
        fn canvas_draw_bitmap(c: Pin<&mut Canvas2D>, b: &Bitmap, x: f64, y: f64, w: f64, h: f64, mirrored: bool);
        fn canvas_draw_retained(c: Pin<&mut Canvas2D>, b: &RetainedBitmap, x: f64, y: f64, w: f64, h: f64, mirrored: bool);
        fn canvas_draw_dmabuf(c: Pin<&mut Canvas2D>, i: &DmaBufImage, x: f64, y: f64, w: f64, h: f64, mirrored: bool) -> bool;
        fn canvas_blur_backdrop(c: Pin<&mut Canvas2D>, p: &Path, radius: f64);
        fn canvas_blur_backdrop_saturated(c: Pin<&mut Canvas2D>, p: &Path, radius: f64, saturation: f64);
        fn canvas_blur_backdrop_below_groups(c: Pin<&mut Canvas2D>, p: &Path, radius: f64, saturation: f64);
        fn canvas_begin_group(c: Pin<&mut Canvas2D>);
        fn canvas_end_group(c: Pin<&mut Canvas2D>);
        fn canvas_draw_text(c: Pin<&mut Canvas2D>, l: Pin<&mut TextLayout>, x: f64, y: f64);
    }
}

// ---------------------------------------------------------------------------------------------
// Values
// ---------------------------------------------------------------------------------------------

/// A colour with floating-point components, 0 to 1, not premultiplied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorF {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    pub alpha: f64,
}

impl ColorF {
    pub const fn new(red: f64, green: f64, blue: f64, alpha: f64) -> ColorF {
        ColorF { red, green, blue, alpha }
    }
    pub const TRANSPARENT: ColorF = ColorF::new(0.0, 0.0, 0.0, 0.0);
    pub const BLACK: ColorF = ColorF::new(0.0, 0.0, 0.0, 1.0);
    fn from_vec(v: Vec<f64>) -> ColorF {
        let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
        ColorF::new(g(0), g(1), g(2), v.get(3).copied().unwrap_or(1.0))
    }
}

impl From<Color> for ColorF {
    fn from(c: Color) -> ColorF {
        let v = c.argb();
        let ch = |shift: u32| ((v >> shift) & 0xFF) as f64 / 255.0;
        ColorF::new(ch(16), ch(8), ch(0), ch(24))
    }
}

/// A point on a gradient: where (0 to 1) and what colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientStopF {
    pub offset: f64,
    pub color: ColorF,
}

fn flat_stops(stops: &[GradientStopF]) -> Vec<f64> {
    stops
        .iter()
        .flat_map(|s| [s.offset, s.color.red, s.color.green, s.color.blue, s.color.alpha])
        .collect()
}

/// An affine transform: `x' = m11 x + m21 y + dx`, `y' = m12 x + m22 y + dy`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub m11: f64,
    pub m12: f64,
    pub m21: f64,
    pub m22: f64,
    pub dx: f64,
    pub dy: f64,
}

impl Transform {
    pub const IDENTITY: Transform = Transform { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };
    pub fn translate(dx: f64, dy: f64) -> Transform {
        Transform { dx, dy, ..Transform::IDENTITY }
    }
    pub fn scale(sx: f64, sy: f64) -> Transform {
        Transform { m11: sx, m22: sy, ..Transform::IDENTITY }
    }
    /// Degrees, clockwise on screen.
    pub fn rotate(degrees: f64) -> Transform {
        let (s, c) = degrees.to_radians().sin_cos();
        Transform { m11: c, m12: s, m21: -s, m22: c, dx: 0.0, dy: 0.0 }
    }
    pub fn map(&self, p: Point) -> Point {
        Point::new(self.m11 * p.x + self.m21 * p.y + self.dx, self.m12 * p.x + self.m22 * p.y + self.dy)
    }
}

impl Default for Transform {
    fn default() -> Self {
        Transform::IDENTITY
    }
}

/// How drawing combines with what is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Composite {
    SourceOver = 0,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    SoftLight,
    HardLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
    Clear,
    Copy,
    SourceIn,
    SourceOut,
    SourceAtop,
    DestinationOver,
    DestinationIn,
    DestinationOut,
    DestinationAtop,
    Xor,
    Lighter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Smoothing {
    None = 0,
    Low = 1,
    Medium = 2,
    High = 3,
}

// ---------------------------------------------------------------------------------------------
// Bitmaps kept for many draws
// ---------------------------------------------------------------------------------------------

/// A bitmap copied once to be drawn many times: a GPU canvas uploads it on its first draw and
/// keeps the texture while any copy of the handle lives.
pub struct RetainedBitmap {
    inner: UniquePtr<ffi::RetainedBitmap>,
}

impl RetainedBitmap {
    pub fn new(bitmap: &Bitmap) -> Option<RetainedBitmap> {
        let inner = ffi::retained_new(&bitmap.inner);
        (!inner.is_null()).then_some(RetainedBitmap { inner })
    }
    pub fn width(&self) -> i32 {
        ffi::retained_width(&self.inner)
    }
    pub fn height(&self) -> i32 {
        ffi::retained_height(&self.inner)
    }
    /// The bytes the handle keeps.
    pub fn byte_count(&self) -> usize {
        ffi::retained_byte_count(&self.inner)
    }
    /// Copies `rect` of `bitmap`, which has this one's size, in; every copy of the handle shows
    /// it. Does nothing when the sizes differ or `rect` leaves the bitmap.
    pub fn update(&mut self, bitmap: &Bitmap, rect: (i32, i32, i32, i32)) {
        ffi::retained_update(self.inner.pin_mut(), &bitmap.inner, rect.0, rect.1, rect.2, rect.3);
    }
}

impl Clone for RetainedBitmap {
    fn clone(&self) -> Self {
        RetainedBitmap { inner: ffi::retained_clone(&self.inner) }
    }
}

/// One plane of a DMA-BUF.
#[derive(Clone, Copy, Debug)]
pub struct DmaBufPlane {
    /// Duplicated by the toolkit; yours stays yours.
    pub fd: RawFd,
    pub offset: u32,
    pub stride: u32,
}

/// A picture another process draws into a DMA-BUF, which a GPU canvas draws without reading it
/// into memory. A canvas that paints in software, or a driver that cannot take the buffer, does
/// not draw it.
pub struct DmaBufImage {
    inner: UniquePtr<ffi::DmaBufImage>,
}

impl DmaBufImage {
    /// `fourcc` is a DRM format code, `modifier` the DRM format modifier. `None` when the
    /// description is unusable.
    pub fn new(width: i32, height: i32, fourcc: u32, modifier: u64, planes: &[DmaBufPlane]) -> Option<DmaBufImage> {
        let list: Vec<ffi::PlaneData> =
            planes.iter().map(|p| ffi::PlaneData { fd: p.fd, offset: p.offset, stride: p.stride }).collect();
        let inner = ffi::dmabuf_new(width, height, fourcc, modifier, &list);
        (!inner.is_null()).then_some(DmaBufImage { inner })
    }
    pub fn width(&self) -> i32 {
        ffi::dmabuf_width(&self.inner)
    }
    pub fn height(&self) -> i32 {
        ffi::dmabuf_height(&self.inner)
    }
    /// The owner's drawing into the buffer is done once the sync file signals; the next draw has
    /// the GPU wait for it. The descriptor is taken, and replaces an earlier one.
    pub fn set_ready_fence(&mut self, fence: OwnedFd) {
        ffi::dmabuf_set_ready_fence(self.inner.pin_mut(), fence.into_raw_fd());
    }
}

impl Clone for DmaBufImage {
    fn clone(&self) -> Self {
        DmaBufImage { inner: ffi::dmabuf_clone(&self.inner) }
    }
}

// ---------------------------------------------------------------------------------------------
// Canvas2D
// ---------------------------------------------------------------------------------------------

/// Free-form drawing: paths filled and stroked through a transform, inside clips, with gradients,
/// images, shadows, compositing modes and groups. Nothing is snapped to the device grid; text alone
/// goes on whole device pixels. State changes last until [`restore`](Self::restore) returns to an
/// earlier [`save`](Self::save); saves left open are restored when the canvas drops.
pub struct Canvas2D<'a> {
    inner: UniquePtr<ffi::Canvas2D>,
    saves: usize,
    groups: usize,
    _borrow: PhantomData<&'a mut ()>,
}

impl<'a> Canvas2D<'a> {
    /// Over what the painter draws: units are its logical pixels from its origin, y down.
    pub fn over_painter(painter: &'a mut Painter<'_>) -> Option<Canvas2D<'a>> {
        Canvas2D::wrap(ffi::canvas_over_painter(painter.raw()))
    }
    /// Over a bitmap in `Argb32Premultiplied` or `Rgba8888Premultiplied`: units are its pixels,
    /// y down.
    pub fn over_bitmap(bitmap: &'a mut Bitmap) -> Option<Canvas2D<'a>> {
        Canvas2D::wrap(ffi::canvas_over_bitmap(bitmap.inner.pin_mut()))
    }
    fn wrap(inner: UniquePtr<ffi::Canvas2D>) -> Option<Canvas2D<'a>> {
        (!inner.is_null()).then_some(Canvas2D { inner, saves: 0, groups: 0, _borrow: PhantomData })
    }
    fn c(&mut self) -> std::pin::Pin<&mut ffi::Canvas2D> {
        self.inner.pin_mut()
    }

    pub fn save(&mut self) {
        ffi::canvas_save(self.c());
        self.saves += 1;
    }
    /// Returns to the last [`save`](Self::save); does nothing without one.
    pub fn restore(&mut self) {
        if self.saves > 0 {
            ffi::canvas_restore(self.c());
            self.saves -= 1;
        }
    }

    /// From the coordinates drawn in to the canvas's own units.
    pub fn transform(&self) -> Transform {
        let v = ffi::canvas_transform(&self.inner);
        Transform { m11: v[0], m12: v[1], m21: v[2], m22: v[3], dx: v[4], dy: v[5] }
    }
    pub fn set_transform(&mut self, t: Transform) {
        ffi::canvas_set_transform(self.c(), t.m11, t.m12, t.m21, t.m22, t.dx, t.dy);
    }
    /// Applies before the current transform.
    pub fn concat(&mut self, t: Transform) {
        ffi::canvas_concat(self.c(), t.m11, t.m12, t.m21, t.m22, t.dx, t.dy);
    }
    pub fn translate(&mut self, dx: f64, dy: f64) {
        ffi::canvas_translate(self.c(), dx, dy);
    }
    pub fn scale(&mut self, sx: f64, sy: f64) {
        ffi::canvas_scale(self.c(), sx, sy);
    }
    /// Clockwise on screen for positive angles.
    pub fn rotate(&mut self, radians: f64) {
        ffi::canvas_rotate(self.c(), radians);
    }
    /// Device pixels per unit, under the current transform.
    pub fn device_scale(&self) -> f64 {
        ffi::canvas_device_scale(&self.inner)
    }

    pub fn clip_to_rect(&mut self, rect: Rect) {
        ffi::canvas_clip_to_rect(self.c(), rect.x, rect.y, rect.width, rect.height);
    }
    pub fn clip_to_path(&mut self, path: &Path) {
        ffi::canvas_clip_to_path(self.c(), &path.inner);
    }
    /// Drawing from here on is kept by the alpha of the bitmap stretched over `rect`, and nowhere
    /// outside it.
    pub fn clip_to_bitmap(&mut self, bitmap: &Bitmap, rect: Rect, mirrored: bool) {
        ffi::canvas_clip_to_bitmap(self.c(), &bitmap.inner, rect.x, rect.y, rect.width, rect.height, mirrored);
    }
    pub fn clip_to_retained(&mut self, bitmap: &RetainedBitmap, rect: Rect, mirrored: bool) {
        ffi::canvas_clip_to_retained(self.c(), &bitmap.inner, rect.x, rect.y, rect.width, rect.height, mirrored);
    }
    /// The clip's bounds in the current coordinates.
    pub fn clip_bounds(&self) -> Rect {
        let v = ffi::canvas_clip_bounds(&self.inner);
        Rect::new(v[0], v[1], v[2], v[3])
    }

    pub fn set_global_alpha(&mut self, alpha: f64) {
        ffi::canvas_set_global_alpha(self.c(), alpha);
    }
    pub fn global_alpha(&self) -> f64 {
        ffi::canvas_global_alpha(&self.inner)
    }
    pub fn set_composite(&mut self, composite: Composite) {
        ffi::canvas_set_composite(self.c(), composite as i32);
    }
    pub fn set_antialias(&mut self, antialias: bool) {
        ffi::canvas_set_antialias(self.c(), antialias);
    }
    pub fn set_image_smoothing(&mut self, smoothing: Smoothing) {
        ffi::canvas_set_image_smoothing(self.c(), smoothing as i32);
    }
    pub fn set_fill_color(&mut self, color: impl Into<ColorF>) {
        let c = color.into();
        ffi::canvas_set_fill_color(self.c(), c.red, c.green, c.blue, c.alpha);
    }
    pub fn set_stroke_color(&mut self, color: impl Into<ColorF>) {
        let c = color.into();
        ffi::canvas_set_stroke_color(self.c(), c.red, c.green, c.blue, c.alpha);
    }
    pub fn fill_color(&self) -> ColorF {
        ColorF::from_vec(ffi::canvas_fill_color(&self.inner))
    }
    pub fn stroke_color(&self) -> ColorF {
        ColorF::from_vec(ffi::canvas_stroke_color(&self.inner))
    }
    pub fn set_line_width(&mut self, width: f64) {
        ffi::canvas_set_line_width(self.c(), width);
    }
    pub fn line_width(&self) -> f64 {
        ffi::canvas_line_width(&self.inner)
    }
    pub fn set_line_cap(&mut self, cap: LineCap) {
        ffi::canvas_set_line_cap(self.c(), cap as i32);
    }
    pub fn set_line_join(&mut self, join: LineJoin) {
        ffi::canvas_set_line_join(self.c(), join as i32);
    }
    pub fn set_miter_limit(&mut self, limit: f64) {
        ffi::canvas_set_miter_limit(self.c(), limit);
    }
    /// Alternating dash and gap lengths, starting `offset` into the pattern; empty for solid
    /// lines.
    pub fn set_line_dash(&mut self, lengths: &[f64], offset: f64) {
        ffi::canvas_set_line_dash(self.c(), lengths, offset);
    }
    /// A shadow under what is filled and stroked from here on. The offset and blur are in the
    /// canvas's own units, untouched by the transform; a transparent colour turns it off.
    pub fn set_shadow(&mut self, offset: Point, blur: f64, color: impl Into<ColorF>) {
        let c = color.into();
        ffi::canvas_set_shadow(self.c(), offset.x, offset.y, blur, c.red, c.green, c.blue, c.alpha);
    }

    pub fn fill_path(&mut self, path: &Path) {
        ffi::canvas_fill_path(self.c(), &path.inner);
    }
    pub fn stroke_path(&mut self, path: &Path) {
        ffi::canvas_stroke_path(self.c(), &path.inner);
    }
    pub fn fill_rect(&mut self, rect: Rect) {
        ffi::canvas_fill_rect(self.c(), rect.x, rect.y, rect.width, rect.height);
    }
    pub fn stroke_rect(&mut self, rect: Rect) {
        ffi::canvas_stroke_rect(self.c(), rect.x, rect.y, rect.width, rect.height);
    }
    /// Transparent pixels, whatever the composite mode.
    pub fn clear_rect(&mut self, rect: Rect) {
        ffi::canvas_clear_rect(self.c(), rect.x, rect.y, rect.width, rect.height);
    }
    /// Fills the clip with a gradient from `start` to `end`; beyond an end the colours carry on
    /// only when told to.
    pub fn fill_linear_gradient(&mut self, stops: &[GradientStopF], start: Point, end: Point, pad_start: bool, pad_end: bool) {
        ffi::canvas_fill_linear_gradient(self.c(), &flat_stops(stops), start.x, start.y, end.x, end.y, pad_start, pad_end);
    }
    /// Between the circle at `start` of `start_radius` and the one at `end`.
    #[allow(clippy::too_many_arguments)]
    pub fn fill_radial_gradient(
        &mut self,
        stops: &[GradientStopF],
        start: Point,
        start_radius: f64,
        end: Point,
        end_radius: f64,
        pad_start: bool,
        pad_end: bool,
    ) {
        ffi::canvas_fill_radial_gradient(
            self.c(),
            &flat_stops(stops),
            start.x,
            start.y,
            start_radius,
            end.x,
            end.y,
            end_radius,
            pad_start,
            pad_end,
        );
    }
    /// Scaled into the rect, its first row at the rect's top, or at its bottom when mirrored.
    pub fn draw_bitmap(&mut self, bitmap: &Bitmap, rect: Rect, mirrored: bool) {
        ffi::canvas_draw_bitmap(self.c(), &bitmap.inner, rect.x, rect.y, rect.width, rect.height, mirrored);
    }
    pub fn draw_retained(&mut self, bitmap: &RetainedBitmap, rect: Rect, mirrored: bool) {
        ffi::canvas_draw_retained(self.c(), &bitmap.inner, rect.x, rect.y, rect.width, rect.height, mirrored);
    }
    /// `false` when this canvas cannot draw it; nothing is drawn then.
    pub fn draw_dma_buf(&mut self, image: &DmaBufImage, rect: Rect, mirrored: bool) -> bool {
        ffi::canvas_draw_dmabuf(self.c(), &image.inner, rect.x, rect.y, rect.width, rect.height, mirrored)
    }

    /// Replaces what is already drawn inside the path, and the clip, by it blurred: a Gaussian of
    /// `radius` (the canvas's units), sampling what lies around the path too. A frosted panel's
    /// backdrop.
    pub fn blur_backdrop(&mut self, path: &Path, radius: f64) {
        ffi::canvas_blur_backdrop(self.c(), &path.inner, radius);
    }
    /// The same, with the blurred backdrop's saturation scaled (1 leaves it, above 1 deepens it).
    pub fn blur_backdrop_saturated(&mut self, path: &Path, radius: f64, saturation: f64) {
        ffi::canvas_blur_backdrop_saturated(self.c(), &path.inner, radius, saturation);
    }
    /// As the saturated one, except that inside a group it blurs what lies under the whole group
    /// stack instead of the group's layer.
    pub fn blur_backdrop_below_groups(&mut self, path: &Path, radius: f64, saturation: f64) {
        ffi::canvas_blur_backdrop_below_groups(self.c(), &path.inner, radius, saturation);
    }

    /// Drawing from here on is a group, composited as one at the matching
    /// [`end_group`](Self::end_group) with the global alpha, composite mode and shadow of the
    /// begin.
    pub fn begin_group(&mut self) {
        ffi::canvas_begin_group(self.c());
        self.groups += 1;
    }
    pub fn end_group(&mut self) {
        if self.groups > 0 {
            ffi::canvas_end_group(self.c());
            self.groups -= 1;
        }
    }

    /// The layout's lines with their top left at `origin`, mapped through the transform, upright
    /// and on whole device pixels. Lay the layout out at [`device_scale`](Self::device_scale).
    pub fn draw_text(&mut self, layout: &mut TextLayout, origin: Point) {
        ffi::canvas_draw_text(self.c(), layout.inner.pin_mut(), origin.x, origin.y);
    }
}

impl Drop for Canvas2D<'_> {
    fn drop(&mut self) {
        while self.groups > 0 {
            self.end_group();
        }
        while self.saves > 0 {
            self.restore();
        }
    }
}
