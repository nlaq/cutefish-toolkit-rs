use std::env;

// One `#[cxx::bridge]` per module; a module's C++ lives in `<module>_shim.cc`.
const BRIDGES: &[&str] = &["src/lib.rs", "src/progress.rs", "src/effects.rs", "src/controls.rs", "src/containers.rs", "src/window.rs", "src/dialogs.rs", "src/popups.rs", "src/theme.rs", "src/images.rs", "src/painter.rs", "src/custom.rs", "src/text.rs", "src/animation.rs", "src/window_controls.rs", "src/bubble.rs", "src/canvas.rs"];
const SHIMS: &[&str] = &["src/shim.cc", "src/progress_shim.cc", "src/effects_shim.cc", "src/controls_shim.cc", "src/containers_shim.cc", "src/window_shim.cc", "src/dialogs_shim.cc", "src/popups_shim.cc", "src/theme_shim.cc", "src/images_shim.cc", "src/painter_shim.cc", "src/custom_shim.cc", "src/text_shim.cc", "src/animation_shim.cc", "src/window_controls_shim.cc", "src/bubble_shim.cc", "src/canvas_shim.cc"];

fn main() {
    // Where the toolkit's headers are: `<prefix>/include/cutefish-toolkit` once installed,
    // or the `src` directory of a source checkout.
    let include = env::var("CUTEFISH_TOOLKIT_INCLUDE")
        .unwrap_or_else(|_| "/usr/include/cutefish-toolkit".to_string());
    println!("cargo:rerun-if-env-changed=CUTEFISH_TOOLKIT_INCLUDE");
    println!("cargo:rerun-if-env-changed=CUTEFISH_TOOLKIT_LIB");
    for file in BRIDGES.iter().chain(SHIMS) {
        println!("cargo:rerun-if-changed={file}");
    }
    println!("cargo:rerun-if-changed=src");

    cxx_build::bridges(BRIDGES)
        .files(SHIMS)
        .include(&include)
        .std("c++20")
        .flag_if_supported("-Wno-unused-parameter")
        .compile("cutefish-toolkit-shim");

    if let Ok(dir) = env::var("CUTEFISH_TOOLKIT_LIB") {
        println!("cargo:rustc-link-search=native={dir}");
    }
    println!("cargo:rustc-link-lib=dylib=cutefish-toolkit");
}
