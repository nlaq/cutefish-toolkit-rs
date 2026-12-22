//! [`BubbleShape`], the outline popups use, and the keyboard convention.

use crate::{ArrowEdge, Path, Rect};

#[cxx::bridge(namespace = "cutefish_rs_bubble")]
pub(crate) mod ffi {
    struct BubbleData {
        width: f64,
        height: f64,
        radius: f64,
        continuous_corners: bool,
        arrow_edge: i32,
        arrow_position: f64,
        arrow_width: f64,
        arrow_length: f64,
        arrow_tip_radius: f64,
        arrow_base_radius: f64,
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/bubble_shim.h");

        #[namespace = "cutefish::ui"]
        type Path = crate::painter::ffi::Path;

        fn bubble_body_rect(d: &BubbleData) -> Vec<f64>;
        fn bubble_arrow_visible(d: &BubbleData) -> bool;
        fn bubble_minimum_edge_length(d: &BubbleData) -> f64;
        fn bubble_path(d: &BubbleData) -> UniquePtr<Path>;
        fn uses_command_keys() -> bool;
    }
}

/// A rounded body with an arrow standing out of one edge, pointing at what opened it. The same
/// outline is what a popup paints and hands to the compositor as its blur shape. Logical pixels,
/// the shape's own coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BubbleShape {
    /// The whole shape, arrow included.
    pub width: f64,
    pub height: f64,
    pub radius: f64,
    pub continuous_corners: bool,
    pub arrow_edge: ArrowEdge,
    /// Where the tip points, along the edge: x for top and bottom, y otherwise.
    pub arrow_position: f64,
    pub arrow_width: f64,
    pub arrow_length: f64,
    pub arrow_tip_radius: f64,
    pub arrow_base_radius: f64,
}

impl Default for BubbleShape {
    fn default() -> Self {
        BubbleShape {
            width: 0.0,
            height: 0.0,
            radius: 0.0,
            continuous_corners: true,
            arrow_edge: ArrowEdge::None,
            arrow_position: 0.0,
            arrow_width: 12.0,
            arrow_length: 6.0,
            arrow_tip_radius: 1.8,
            arrow_base_radius: 4.0,
        }
    }
}

impl BubbleShape {
    fn data(&self) -> ffi::BubbleData {
        ffi::BubbleData {
            width: self.width,
            height: self.height,
            radius: self.radius,
            continuous_corners: self.continuous_corners,
            arrow_edge: self.arrow_edge as i32,
            arrow_position: self.arrow_position,
            arrow_width: self.arrow_width,
            arrow_length: self.arrow_length,
            arrow_tip_radius: self.arrow_tip_radius,
            arrow_base_radius: self.arrow_base_radius,
        }
    }
    /// The part that is not arrow; content belongs in here. The arrow's length is reserved on its
    /// edge even when the edge is too short to show it.
    pub fn body_rect(&self) -> Rect {
        let v = ffi::bubble_body_rect(&self.data());
        Rect::new(v[0], v[1], v[2], v[3])
    }
    pub fn arrow_visible(&self) -> bool {
        ffi::bubble_arrow_visible(&self.data())
    }
    /// The narrowest edge that still shows the arrow.
    pub fn minimum_edge_length(&self) -> f64 {
        ffi::bubble_minimum_edge_length(&self.data())
    }
    pub fn path(&self) -> Path {
        Path::wrap(ffi::bubble_path(&self.data()))
    }
}

/// Whether the session's keyboard settings use the Command convention, from
/// `org.cutefish.Keyboard1`. False until known.
pub fn uses_command_keys() -> bool {
    ffi::uses_command_keys()
}
