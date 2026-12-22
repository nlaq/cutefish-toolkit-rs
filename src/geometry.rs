//! Plain value types shared by every module. All lengths are logical pixels.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Margins {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }
}

impl Size {
    pub const fn new(width: f64, height: f64) -> Self {
        Size { width, height }
    }
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Rect { x, y, width, height }
    }

    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.x + self.width && p.y < self.y + self.height
    }
}

impl Margins {
    pub const fn new(left: f64, top: f64, right: f64, bottom: f64) -> Self {
        Margins { left, top, right, bottom }
    }

    pub const fn all(m: f64) -> Self {
        Margins { left: m, top: m, right: m, bottom: m }
    }
}

/// An sRGB colour with straight alpha, packed as `0xAARRGGBB` like the toolkit's
/// `Color::argb()`. Pass `.argb()` across the FFI and rebuild with `Color::from_argb` there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u32);

impl Color {
    pub const TRANSPARENT: Color = Color(0);
    pub const BLACK: Color = Color(0xFF00_0000);
    pub const WHITE: Color = Color(0xFFFF_FFFF);

    /// Opaque, from `0xRRGGBB`.
    pub const fn rgb(value: u32) -> Self {
        Color(0xFF00_0000 | (value & 0x00FF_FFFF))
    }

    pub const fn from_argb(value: u32) -> Self {
        Color(value)
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Color((a as u32) << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32)
    }

    pub const fn argb(self) -> u32 {
        self.0
    }

    pub const fn with_alpha(self, alpha: f64) -> Self {
        let a = (alpha * 255.0 + 0.5) as u32;
        Color((self.0 & 0x00FF_FFFF) | (a & 0xFF) << 24)
    }
}
