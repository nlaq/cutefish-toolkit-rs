//! `ProgressBar` and `BusyIndicator`.

use std::pin::Pin;

use crate::{Container, Handle};

#[cxx::bridge(namespace = "cutefish_rs_progress")]
mod ffi {
    unsafe extern "C++" {
        include!("cutefish-toolkit/src/progress_shim.h");

        // The same C++ type as the core bridge's, so views can pass between bridges.
        #[namespace = "cutefish::ui"]
        type View = crate::ffi::View;

        fn progress_bar_new() -> UniquePtr<View>;
        fn progress_bar_set_value(view: Pin<&mut View>, value: f64);
        fn progress_bar_set_indeterminate(view: Pin<&mut View>, indeterminate: bool);

        fn busy_indicator_new() -> UniquePtr<View>;
        fn busy_indicator_set_running(view: Pin<&mut View>, running: bool);
        fn busy_indicator_set_duration_ms(view: Pin<&mut View>, milliseconds: i64);
    }
}

/// Marker for [`Handle`]: a determinate or indeterminate progress bar.
pub struct ProgressBar;
/// Marker for [`Handle`]: a spinning busy indicator.
pub struct BusyIndicator;

impl<K: Container> Handle<K> {
    pub fn progress_bar(&self) -> Handle<ProgressBar> {
        self.child(ffi::progress_bar_new())
    }

    pub fn busy_indicator(&self) -> Handle<BusyIndicator> {
        self.child(ffi::busy_indicator_new())
    }
}

impl Handle<ProgressBar> {
    /// `0.0..=1.0`.
    pub fn set_value(&self, value: f64) {
        self.with(|v: Pin<&mut crate::ffi::View>| ffi::progress_bar_set_value(v, value));
    }

    pub fn set_indeterminate(&self, indeterminate: bool) {
        self.with(|v| ffi::progress_bar_set_indeterminate(v, indeterminate));
    }
}

impl Handle<BusyIndicator> {
    pub fn set_running(&self, running: bool) {
        self.with(|v| ffi::busy_indicator_set_running(v, running));
    }

    pub fn set_duration(&self, duration: std::time::Duration) {
        self.with(|v| ffi::busy_indicator_set_duration_ms(v, duration.as_millis() as i64));
    }
}
