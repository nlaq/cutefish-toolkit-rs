//! [`Animation`]: eased progress from 0 to 1, ticked by a window's frames.

use std::pin::Pin;
use std::time::Duration;

use cxx::UniquePtr;

use crate::{Alive, Window};

#[cxx::bridge(namespace = "cutefish_rs_animation")]
pub(crate) mod ffi {
    extern "Rust" {
        type UnitCb;
        type F64Cb;
        fn call_unit(cb: &mut UnitCb);
        fn call_f64(cb: &mut F64Cb, v: f64);
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/animation_shim.h");

        #[namespace = "cutefish::ui"]
        type Window = crate::ffi::Window;
        #[namespace = "cutefish::ui"]
        type Animation;

        fn animation_new(window: Pin<&mut Window>) -> UniquePtr<Animation>;
        fn animation_set_duration(a: Pin<&mut Animation>, milliseconds: i64);
        fn animation_set_easing(a: Pin<&mut Animation>, easing: i32);
        fn animation_set_loops(a: Pin<&mut Animation>, loops: i32);
        fn animation_set_alternating(a: Pin<&mut Animation>, alternating: bool);
        fn animation_start(a: Pin<&mut Animation>);
        fn animation_stop(a: Pin<&mut Animation>);
        fn animation_pause(a: Pin<&mut Animation>);
        fn animation_resume(a: Pin<&mut Animation>);
        fn animation_is_running(a: &Animation) -> bool;
        fn animation_on_update(a: Pin<&mut Animation>, cb: Box<F64Cb>);
        fn animation_on_finished(a: Pin<&mut Animation>, cb: Box<UnitCb>);
    }
}

pub(crate) struct UnitCb(Box<dyn FnMut()>);
pub(crate) struct F64Cb(Box<dyn FnMut(f64)>);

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
fn call_f64(cb: &mut F64Cb, v: f64) {
    guard(|| (cb.0)(v))
}

/// The curve of the progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    Linear = 0,
    InOutCubic = 1,
    OutCubic = 2,
    OutSine = 3,
    InOutQuad = 4,
    OutQuad = 5,
    InQuad = 6,
}

/// Runs on its window's frames: every rendered frame ticks it once. The defaults are 250 ms,
/// `InOutCubic`, one loop.
pub struct Animation {
    inner: Option<UniquePtr<ffi::Animation>>,
    parent: Alive,
}

impl Animation {
    pub fn new(window: &mut Window) -> Animation {
        let parent = window.alive.clone();
        Animation { inner: Some(ffi::animation_new(window.win())), parent }
    }
    fn a(&mut self) -> Option<Pin<&mut ffi::Animation>> {
        if !self.parent.is_alive() {
            return None;
        }
        self.inner.as_mut().map(|i| i.pin_mut())
    }
    pub fn set_duration(&mut self, duration: Duration) {
        if let Some(a) = self.a() {
            ffi::animation_set_duration(a, duration.as_millis().min(i64::MAX as u128) as i64);
        }
    }
    pub fn set_easing(&mut self, easing: Easing) {
        if let Some(a) = self.a() {
            ffi::animation_set_easing(a, easing as i32);
        }
    }
    /// How many times it runs; at least 1.
    pub fn set_loops(&mut self, loops: u32) {
        if let Some(a) = self.a() {
            ffi::animation_set_loops(a, loops.clamp(1, i32::MAX as u32) as i32);
        }
    }
    /// Runs until stopped.
    pub fn set_infinite(&mut self) {
        if let Some(a) = self.a() {
            ffi::animation_set_loops(a, -1);
        }
    }
    /// Every other loop runs backwards.
    pub fn set_alternating(&mut self, alternating: bool) {
        if let Some(a) = self.a() {
            ffi::animation_set_alternating(a, alternating);
        }
    }
    pub fn start(&mut self) {
        if let Some(a) = self.a() {
            ffi::animation_start(a);
        }
    }
    pub fn stop(&mut self) {
        if let Some(a) = self.a() {
            ffi::animation_stop(a);
        }
    }
    pub fn pause(&mut self) {
        if let Some(a) = self.a() {
            ffi::animation_pause(a);
        }
    }
    pub fn resume(&mut self) {
        if let Some(a) = self.a() {
            ffi::animation_resume(a);
        }
    }
    pub fn is_running(&mut self) -> bool {
        self.a().map_or(false, |a| ffi::animation_is_running(&*a))
    }
    /// The eased progress, from 0 to 1, once a frame.
    pub fn on_update(&mut self, f: impl FnMut(f64) + 'static) {
        if let Some(a) = self.a() {
            ffi::animation_on_update(a, Box::new(F64Cb(Box::new(f))));
        }
    }
    pub fn on_finished(&mut self, f: impl FnMut() + 'static) {
        if let Some(a) = self.a() {
            ffi::animation_on_finished(a, Box::new(UnitCb(Box::new(f))));
        }
    }
}

impl Drop for Animation {
    fn drop(&mut self) {
        // Its destructor reaches into the window; when the window is gone it is leaked instead.
        if !self.parent.is_alive() {
            if let Some(inner) = self.inner.take() {
                std::mem::forget(inner);
            }
        }
    }
}
