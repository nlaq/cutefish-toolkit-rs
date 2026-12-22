//! Bitmaps, images and icons.
//!
//! [`Bitmap`] holds premultiplied pixels (what the GPU wants); [`Image`] holds straight ARGB
//! `u32` pixels (what is easy to edit). Both are plain values: `clone()` copies the pixels.

use cxx::UniquePtr;

use crate::{Color, Container, Handle, Rect};

#[cxx::bridge(namespace = "cutefish_rs_images")]
pub(crate) mod ffi {
    unsafe extern "C++" {
        include!("cutefish-toolkit/src/images_shim.h");

        #[namespace = "cutefish::ui"]
        type View = crate::ffi::View;
        #[namespace = "cutefish::ui"]
        type Window = crate::ffi::Window;
        #[namespace = "cutefish::ui"]
        type Bitmap;
        #[namespace = "cutefish::ui"]
        type Image;

        fn window_set_cursor_image(window: Pin<&mut Window>, image: &Bitmap, scale: i32, hot_x: f64, hot_y: f64);
        fn window_grab(window: Pin<&mut Window>, frame_time_ns: u64) -> UniquePtr<Image>;
        fn view_grab(view: Pin<&mut View>, scale: f64, shift_x: f64, shift_y: f64) -> UniquePtr<Bitmap>;
        fn bitmap_new(width: i32, height: i32, format: i32) -> UniquePtr<Bitmap>;
        fn bitmap_copy_of(pixels: &[u8], width: i32, height: i32, stride: usize, format: i32) -> UniquePtr<Bitmap>;
        fn bitmap_decode_file(path: &str, box_width: i32, box_height: i32, scaling: i32, auto_transform: bool) -> UniquePtr<Bitmap>;
        fn bitmap_decode(bytes: &[u8], box_width: i32, box_height: i32, scaling: i32, auto_transform: bool) -> UniquePtr<Bitmap>;
        fn bitmap_clone(view: &Bitmap) -> UniquePtr<Bitmap>;
        fn bitmap_width(view: &Bitmap) -> i32;
        fn bitmap_height(view: &Bitmap) -> i32;
        fn bitmap_format(view: &Bitmap) -> i32;
        fn bitmap_stride(view: &Bitmap) -> usize;
        fn bitmap_bytes(view: &Bitmap) -> &[u8];
        fn bitmap_bytes_mut(view: Pin<&mut Bitmap>) -> &mut [u8];
        fn bitmap_pixel(view: &Bitmap, x: i32, y: i32) -> u32;
        fn bitmap_set_pixel(view: Pin<&mut Bitmap>, x: i32, y: i32, argb: u32);
        fn bitmap_fill(view: Pin<&mut Bitmap>, argb: u32);
        fn bitmap_converted(view: &Bitmap, format: i32) -> UniquePtr<Bitmap>;
        fn bitmap_scaled(view: &Bitmap, width: i32, height: i32, smooth: bool) -> UniquePtr<Bitmap>;
        fn bitmap_copy_rect(view: &Bitmap, x: i32, y: i32, width: i32, height: i32) -> UniquePtr<Bitmap>;
        fn bitmap_mirrored(view: &Bitmap, horizontal: bool, vertical: bool) -> UniquePtr<Bitmap>;
        fn bitmap_save_png(view: &Bitmap, path: &str) -> bool;
        fn bitmap_encode_png(view: &Bitmap) -> Vec<u8>;
        fn bitmap_equals(view: &Bitmap, a1: &Bitmap) -> bool;
        fn image_new(width: i32, height: i32) -> UniquePtr<Image>;
        fn image_from_file(path: &str) -> UniquePtr<Image>;
        fn image_clone(view: &Image) -> UniquePtr<Image>;
        fn image_width(view: &Image) -> i32;
        fn image_height(view: &Image) -> i32;
        fn image_pixels(view: &Image) -> &[u32];
        fn image_pixels_mut(view: Pin<&mut Image>) -> &mut [u32];
        fn image_save_png(view: &Image, path: &str) -> bool;
        fn image_encode_png(view: &Image) -> Vec<u8>;
        fn make_icon(name: &str, size: f64) -> UniquePtr<View>;
        fn icon_register_glyph(name: &str, svg: &str);
        fn icon_set_icon_name(view: Pin<&mut View>, a1: &str);
        fn icon_icon_name(view: &View) -> String;
        fn icon_set_color(view: Pin<&mut View>, has: bool, argb: u32);
        fn icon_set_size(view: Pin<&mut View>, a1: f64);
        fn image_view_set_image(view: Pin<&mut View>, a1: &Image, device_pixel_ratio: f64);
    }
}

/// How the pixels of a [`Bitmap`] are stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitmapFormat {
    /// `0xAARRGGBB` words with premultiplied alpha.
    Argb32Premultiplied = 0,
    /// Bytes R, G, B, A with premultiplied alpha.
    Rgba8888Premultiplied = 1,
    /// One alpha byte per pixel.
    Alpha8 = 2,
}

impl BitmapFormat {
    fn from_i32(v: i32) -> BitmapFormat {
        match v {
            1 => BitmapFormat::Rgba8888Premultiplied,
            2 => BitmapFormat::Alpha8,
            _ => BitmapFormat::Argb32Premultiplied,
        }
    }
    /// Bytes per pixel.
    pub fn bytes_per_pixel(self) -> usize {
        if self == BitmapFormat::Alpha8 { 1 } else { 4 }
    }
}

/// How a decoded bitmap is fitted to a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitmapScaling {
    Stretch = 0,
    /// Inside the box, keeping the aspect ratio.
    Fit = 1,
    /// Covering the box, keeping the aspect ratio.
    Cover = 2,
}

/// A pixel buffer.
pub struct Bitmap {
    pub(crate) inner: UniquePtr<ffi::Bitmap>,
}

impl Bitmap {
    /// A cleared bitmap; `None` for a zero or huge size.
    pub fn new(width: i32, height: i32, format: BitmapFormat) -> Option<Bitmap> {
        Bitmap::wrap(ffi::bitmap_new(width, height, format as i32))
    }
    pub(crate) fn wrap(inner: UniquePtr<ffi::Bitmap>) -> Option<Bitmap> {
        (!inner.is_null()).then_some(Bitmap { inner })
    }
    /// Copies `pixels` (rows `stride` bytes apart); `None` if the slice is too short.
    pub fn from_pixels(pixels: &[u8], width: i32, height: i32, stride: usize, format: BitmapFormat) -> Option<Bitmap> {
        Bitmap::wrap(ffi::bitmap_copy_of(pixels, width, height, stride, format as i32))
    }
    /// Decodes an image file (PNG, JPEG, WebP, ...). `fit_box` limits the decoded size.
    pub fn decode_file(path: &str, fit_box: Option<(i32, i32)>, scaling: BitmapScaling, auto_transform: bool) -> Option<Bitmap> {
        let (w, h) = fit_box.unwrap_or((0, 0));
        Bitmap::wrap(ffi::bitmap_decode_file(path, w, h, scaling as i32, auto_transform))
    }
    /// Decodes image bytes.
    pub fn decode(bytes: &[u8], fit_box: Option<(i32, i32)>, scaling: BitmapScaling, auto_transform: bool) -> Option<Bitmap> {
        let (w, h) = fit_box.unwrap_or((0, 0));
        Bitmap::wrap(ffi::bitmap_decode(bytes, w, h, scaling as i32, auto_transform))
    }
    pub fn width(&self) -> i32 {
        ffi::bitmap_width(&self.inner)
    }
    pub fn height(&self) -> i32 {
        ffi::bitmap_height(&self.inner)
    }
    pub fn format(&self) -> BitmapFormat {
        BitmapFormat::from_i32(ffi::bitmap_format(&self.inner))
    }
    /// Bytes from one row to the next.
    pub fn stride(&self) -> usize {
        ffi::bitmap_stride(&self.inner)
    }
    /// All rows, `stride` bytes each.
    pub fn bytes(&self) -> &[u8] {
        ffi::bitmap_bytes(&self.inner)
    }
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        ffi::bitmap_bytes_mut(self.inner.pin_mut())
    }
    /// The pixel as `0xAARRGGBB` (premultiplied for the premultiplied formats); 0 outside.
    pub fn pixel(&self, x: i32, y: i32) -> u32 {
        ffi::bitmap_pixel(&self.inner, x, y)
    }
    pub fn set_pixel(&mut self, x: i32, y: i32, argb: u32) {
        ffi::bitmap_set_pixel(self.inner.pin_mut(), x, y, argb);
    }
    pub fn fill(&mut self, argb: u32) {
        ffi::bitmap_fill(self.inner.pin_mut(), argb);
    }
    pub fn converted(&self, format: BitmapFormat) -> Option<Bitmap> {
        Bitmap::wrap(ffi::bitmap_converted(&self.inner, format as i32))
    }
    pub fn scaled(&self, width: i32, height: i32, smooth: bool) -> Option<Bitmap> {
        Bitmap::wrap(ffi::bitmap_scaled(&self.inner, width, height, smooth))
    }
    /// The part inside `rect` (whole pixels).
    pub fn copy_rect(&self, rect: Rect) -> Option<Bitmap> {
        Bitmap::wrap(ffi::bitmap_copy_rect(
            &self.inner,
            rect.x as i32,
            rect.y as i32,
            rect.width as i32,
            rect.height as i32,
        ))
    }
    pub fn mirrored(&self, horizontal: bool, vertical: bool) -> Option<Bitmap> {
        Bitmap::wrap(ffi::bitmap_mirrored(&self.inner, horizontal, vertical))
    }
    pub fn save_png(&self, path: &str) -> bool {
        ffi::bitmap_save_png(&self.inner, path)
    }
    /// `None` when the bitmap cannot be encoded.
    pub fn encode_png(&self) -> Option<Vec<u8>> {
        let png = ffi::bitmap_encode_png(&self.inner);
        (!png.is_empty()).then_some(png)
    }
    #[allow(dead_code)]
    pub(crate) fn as_ffi(&self) -> &ffi::Bitmap {
        &self.inner
    }
}

impl Clone for Bitmap {
    fn clone(&self) -> Bitmap {
        Bitmap { inner: ffi::bitmap_clone(&self.inner) }
    }
}

impl PartialEq for Bitmap {
    fn eq(&self, other: &Bitmap) -> bool {
        ffi::bitmap_equals(&self.inner, &other.inner)
    }
}

/// A picture of straight `0xAARRGGBB` pixels, `width * height` of them row by row.
pub struct Image {
    inner: UniquePtr<ffi::Image>,
}

impl Image {
    /// A transparent image; `None` for a zero or huge size.
    pub fn new(width: i32, height: i32) -> Option<Image> {
        Image::wrap(ffi::image_new(width, height))
    }
    pub(crate) fn wrap(inner: UniquePtr<ffi::Image>) -> Option<Image> {
        (!inner.is_null()).then_some(Image { inner })
    }
    pub fn from_file(path: &str) -> Option<Image> {
        Image::wrap(ffi::image_from_file(path))
    }
    pub fn width(&self) -> i32 {
        ffi::image_width(&self.inner)
    }
    pub fn height(&self) -> i32 {
        ffi::image_height(&self.inner)
    }
    pub fn pixels(&self) -> &[u32] {
        ffi::image_pixels(&self.inner)
    }
    pub fn pixels_mut(&mut self) -> &mut [u32] {
        ffi::image_pixels_mut(self.inner.pin_mut())
    }
    pub fn pixel(&self, x: i32, y: i32) -> Option<Color> {
        if x < 0 || y < 0 || x >= self.width() || y >= self.height() {
            return None;
        }
        self.pixels().get(y as usize * self.width() as usize + x as usize).map(|p| Color::from_argb(*p))
    }
    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
        let w = self.width();
        if x < 0 || y < 0 || x >= w || y >= self.height() {
            return;
        }
        if let Some(p) = self.pixels_mut().get_mut(y as usize * w as usize + x as usize) {
            *p = color.argb();
        }
    }
    pub fn save_png(&self, path: &str) -> bool {
        ffi::image_save_png(&self.inner, path)
    }
    pub fn encode_png(&self) -> Vec<u8> {
        ffi::image_encode_png(&self.inner)
    }
    pub(crate) fn as_ffi(&self) -> &ffi::Image {
        &self.inner
    }
}

impl Clone for Image {
    fn clone(&self) -> Image {
        Image { inner: ffi::image_clone(&self.inner) }
    }
}

/// A themed icon (from the icon theme or a registered glyph), drawn in one colour.
pub struct Icon;

impl Icon {
    /// Makes `name` an icon drawn from this SVG, ahead of the icon theme.
    pub fn register_glyph(name: &str, svg: &str) {
        ffi::icon_register_glyph(name, svg);
    }
}

impl<K: Container> Handle<K> {
    pub fn icon(&self, name: &str, size: f64) -> Handle<Icon> {
        self.child(ffi::make_icon(name, size))
    }
}

impl Handle<Icon> {
    pub fn set_icon_name(&self, name: &str) {
        self.with(|v| ffi::icon_set_icon_name(v, name));
    }
    pub fn icon_name(&self) -> String {
        self.with(|v| ffi::icon_icon_name(&*v)).unwrap_or_default()
    }
    /// `None` uses the text colour.
    pub fn set_icon_color(&self, color: Option<Color>) {
        self.with(|v| ffi::icon_set_color(v, color.is_some(), color.map_or(0, |c| c.argb())));
    }
    pub fn set_size(&self, size: f64) {
        self.with(|v| ffi::icon_set_size(v, size));
    }
}

impl Handle<crate::ImageView> {
    /// Shows a copy of `image`.
    pub fn set_image(&self, image: &Image, device_pixel_ratio: f64) {
        self.with(|v| ffi::image_view_set_image(v, image.as_ffi(), device_pixel_ratio));
    }
}


impl crate::Window {
    /// The picture the pointer shows over views asking for the image cursor: `image` in device
    /// pixels at `scale` per point, the hot spot in points from its top left.
    pub fn set_cursor_image(&mut self, image: &Bitmap, scale: i32, hot_spot: crate::Point) {
        ffi::window_set_cursor_image(self.win(), &image.inner, scale, hot_spot.x, hot_spot.y);
    }
    /// Renders the content as of the given frame time (CLOCK_MONOTONIC nanoseconds; 0 for now),
    /// off screen.
    pub fn grab(&mut self, frame_time_ns: u64) -> Option<Image> {
        Image::wrap(ffi::window_grab(self.win(), frame_time_ns))
    }
}

impl<K> crate::Handle<K> {
    /// The view and its children drawn alone, as for a drag image: device pixels at `scale` (the
    /// window's when 0), transparent around them, drawn moved by `shift` logical pixels.
    pub fn grab(&self, scale: f64, shift: crate::Point) -> Option<Bitmap> {
        self.with(|v| ffi::view_grab(v, scale, shift.x, shift.y)).and_then(Bitmap::wrap)
    }
}
