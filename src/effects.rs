//! Blur, glass, backdrops and tooltips.
//!
//! The compositor draws blur and glass behind translucent parts of a window
//! (`cutefish_surface_blur_v1`). Check [`Window::background_glass_available`] first: on other
//! compositors the calls are accepted and nothing is drawn.

use std::pin::Pin;

use crate::{ffi as core, Color, Handle, Rect, Window};

#[cxx::bridge(namespace = "cutefish_rs_effects")]
mod ffi {
    unsafe extern "C++" {
        include!("cutefish-toolkit/src/effects_shim.h");

        #[namespace = "cutefish::ui"]
        type View = crate::ffi::View;
        #[namespace = "cutefish::ui"]
        type Window = crate::ffi::Window;

        fn window_set_background_blur(window: Pin<&mut Window>, x: f64, y: f64, w: f64, h: f64, radius: f64);
        fn window_clear_background_blur(window: Pin<&mut Window>);
        fn window_set_background_glass(window: Pin<&mut Window>, material: &[f64]);
        fn window_clear_background_glass(window: Pin<&mut Window>);
        fn window_background_glass_available(window: &Window) -> bool;
        fn window_set_subsurface_blur(window: Pin<&mut Window>, x: f64, y: f64, w: f64, h: f64, radius: f64);
        fn window_clear_subsurface_blur(window: Pin<&mut Window>);
        fn window_set_subsurface_blur_fill(window: Pin<&mut Window>, tint: &[f64], blend: i32, color: &[f64]);
        fn window_set_background_color(window: Pin<&mut Window>, argb: u32);
        fn window_unset_background_color(window: Pin<&mut Window>);
        fn window_set_translucent_subpixel_text(window: Pin<&mut Window>, subpixel: bool);

        fn view_set_backdrop(view: Pin<&mut View>, areas: &[f64], blur: f64, saturation: f64);
        fn view_clear_backdrop(view: Pin<&mut View>);
        fn view_set_layered(view: Pin<&mut View>, layered: bool);

        fn view_set_tool_tip(view: Pin<&mut View>, text: &str);
        fn view_tool_tip(view: &View) -> String;
        fn window_pin_tool_tip(window: Pin<&mut Window>, view: Pin<&mut View>, x: f64, y: f64, w: f64, h: f64, text: &str);
        fn window_unpin_tool_tip(window: Pin<&mut Window>, view: Pin<&mut View>);
    }
}

/// The optical properties of the glass material, as `cutefish_surface_blur_v1` names them. The
/// defaults are the compositor's. Lengths are logical pixels, angles degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassMaterial {
    /// Softens the backdrop before it is refracted; much smaller than a plain blur radius.
    pub blur_sigma: f64,
    /// Width of the roll-off band, the visible lip of the glass.
    pub bevel: f64,
    /// Height of the glass surface above its back face.
    pub depth: f64,
    /// Index of refraction, at least 1.
    pub ior: f64,
    /// Superellipse exponent: low is a dome, high a flat top with a sharp lip.
    pub profile: f64,
    /// Length of the refracted ray inside the glass; may be negative.
    pub displacement: f64,
    /// Red/blue split as a fraction of the offset.
    pub chroma: f64,
    pub light_angle: f64,
    pub specular_intensity: f64,
    pub shininess: f64,
    pub sheen: f64,
    pub ambient_occlusion: f64,
    pub ambient_occlusion_radius: f64,
    /// 1 leaves the backdrop unchanged, 0 is grey.
    pub saturation: f64,
    /// Straight alpha, each component `0.0..=1.0`.
    pub tint: [f64; 4],
    /// An edge drawn by the material instead of the window outline; 0 for none.
    pub rim: f64,
}

impl Default for GlassMaterial {
    fn default() -> Self {
        GlassMaterial {
            blur_sigma: 1.2,
            bevel: 14.0,
            depth: 16.0,
            ior: 1.7,
            profile: 2.5,
            displacement: 36.0,
            chroma: 0.05,
            light_angle: 50.0,
            specular_intensity: 0.0,
            shininess: 42.0,
            sheen: 0.0,
            ambient_occlusion: 0.0,
            ambient_occlusion_radius: 4.0,
            saturation: 1.0,
            tint: [1.0, 1.0, 1.0, 0.12],
            rim: 0.0,
        }
    }
}

impl GlassMaterial {
    fn to_array(self) -> [f64; 19] {
        [
            self.blur_sigma, self.bevel, self.depth, self.ior, self.profile, self.displacement,
            self.chroma, self.light_angle, self.specular_intensity, self.shininess, self.sheen,
            self.ambient_occlusion, self.ambient_occlusion_radius, self.saturation, self.tint[0],
            self.tint[1], self.tint[2], self.tint[3], self.rim,
        ]
    }
}

/// How a colour is blended over a blurred backdrop (the W3C compositing modes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    None = 0,
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
}

/// What a blur lays over the blurred backdrop: a tint, then a colour blended over that. Straight
/// colours as `[r, g, b, a]`, each `0.0..=1.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackdropFill {
    pub tint: [f64; 4],
    pub blend: Blend,
    pub color: [f64; 4],
}

impl Default for BackdropFill {
    fn default() -> Self {
        BackdropFill { tint: [0.0; 4], blend: Blend::None, color: [0.0; 4] }
    }
}

/// A rounded rectangle, in a view's coordinates, whose backdrop is blurred.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackdropArea {
    pub rect: Rect,
    pub radius: f64,
}

impl Window {
    /// The rounded body the compositor blurs behind, outlines and shadows. Give the window a
    /// translucent [`background_color`](Self::set_background_color) to see it.
    pub fn set_background_blur(&mut self, rect: Rect, radius: f64) {
        ffi::window_set_background_blur(self.win(), rect.x, rect.y, rect.width, rect.height, radius);
    }

    pub fn clear_background_blur(&mut self) {
        ffi::window_clear_background_blur(self.win());
    }

    /// Glass instead of the plain blur over the blur rect.
    pub fn set_background_glass(&mut self, material: GlassMaterial) {
        ffi::window_set_background_glass(self.win(), &material.to_array());
    }

    /// The plain blur again.
    pub fn clear_background_glass(&mut self) {
        ffi::window_clear_background_glass(self.win());
    }

    /// Whether the compositor draws the blur and glass asked for.
    pub fn background_glass_available(&mut self) -> bool {
        ffi::window_background_glass_available(&*self.win())
    }

    /// A rounded rect the compositor blurs over the subsurfaces placed below the window (a
    /// GPU-drawn video under translucent content), together with what is behind it.
    pub fn set_subsurface_blur(&mut self, rect: Rect, radius: f64) {
        ffi::window_set_subsurface_blur(self.win(), rect.x, rect.y, rect.width, rect.height, radius);
    }

    pub fn clear_subsurface_blur(&mut self) {
        ffi::window_clear_subsurface_blur(self.win());
    }

    /// What the subsurface blur lays over what it blurred, before the window's own pixels.
    pub fn set_subsurface_blur_fill(&mut self, fill: BackdropFill) {
        ffi::window_set_subsurface_blur_fill(self.win(), &fill.tint, fill.blend as i32, &fill.color);
    }

    /// A colour with alpha makes the window translucent. Unset follows the theme.
    pub fn set_background_color(&mut self, color: Color) {
        ffi::window_set_background_color(self.win(), color.argb());
    }

    pub fn unset_background_color(&mut self) {
        ffi::window_unset_background_color(self.win());
    }

    /// Subpixel text over translucent parts of the window (the default), or greyscale there.
    pub fn set_translucent_subpixel_text(&mut self, subpixel: bool) {
        ffi::window_set_translucent_subpixel_text(self.win(), subpixel);
    }

    /// A tool tip over `rect` of `view` (in the view's coordinates) until unpinned, such as one
    /// showing a control's state. Hover tool tips wait meanwhile.
    pub fn pin_tool_tip<K>(&mut self, view: &Handle<K>, rect: Rect, text: &str) {
        view.with(|v: Pin<&mut core::View>| {
            ffi::window_pin_tool_tip(self.win(), v, rect.x, rect.y, rect.width, rect.height, text)
        });
    }

    pub fn unpin_tool_tip<K>(&mut self, view: &Handle<K>) {
        view.with(|v: Pin<&mut core::View>| ffi::window_unpin_tool_tip(self.win(), v));
    }
}

impl<K> Handle<K> {
    /// Paints the view and its children into a texture of their own, kept until they change, so
    /// opacity and transform changes cost no repaint. Backdrops need it.
    pub fn set_layered(&self, layered: bool) {
        self.with(|v| ffi::view_set_layered(v, layered));
    }

    /// Shown over the view after the pointer rests on it. An empty string for none.
    pub fn set_tool_tip(&self, text: &str) {
        self.with(|v| ffi::view_set_tool_tip(v, text));
    }

    pub fn tool_tip(&self) -> String {
        self.with(|v| ffi::view_tool_tip(&*v)).unwrap_or_default()
    }

    /// A layered view's backdrop: in each rounded rect (the view's coordinates), what the window
    /// composites under the view is blurred by `blur` logical pixels and its saturation
    /// multiplied before the view's texture goes over it. Needs
    /// [`set_layered`](Handle::set_layered) on the view.
    pub fn set_backdrop(&self, areas: &[BackdropArea], blur: f64, saturation: f64) {
        let flat: Vec<f64> = areas
            .iter()
            .flat_map(|a| [a.rect.x, a.rect.y, a.rect.width, a.rect.height, a.radius])
            .collect();
        self.with(|v| ffi::view_set_backdrop(v, &flat, blur, saturation));
    }

    /// No backdrop: the view's texture composites alone.
    pub fn clear_backdrop(&self) {
        self.with(|v| ffi::view_clear_backdrop(v));
    }
}
