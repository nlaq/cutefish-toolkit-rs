# cutefish-toolkit (Rust)

Rust bindings for the [Cutefish UI toolkit](https://github.com/cutefishos) (C++20, Wayland, Skia),
built on [`cxx`](https://cxx.rs): a small C++ shim (`src/shim.cc`) exposes the toolkit as free
functions, and `src/lib.rs` wraps them in a safe, idiomatic API.

```rust
let app = App::new().unwrap();
let root = Column::new();
let label = root.label("Hello from Rust");
root.button("Click me", move || label.set_text("Clicked"));

let mut window = Window::new(&app);
window.set_content(root);
window.show();
app.set_main_menu(Menu::build(|bar| {
    bar.submenu("File", |f| { f.item("Quit", || quit(0)).key("Q", modifiers::CONTROL); });
}));
std::process::exit(app.run());
```

`App::set_main_menu` uses the toolkit's own main-menu support, so the menu appears in the Cutefish
menu bar with no extra work.

Docs: [developer guide](docs/DEVELOPER.md), [widget guide with examples](docs/WIDGETS_GUIDE.md), [full reference](docs/WIDGETS.md).

## Building

1. Build and install the toolkit (`scripts/fetch-skia.sh`, then CMake). It installs
   `libcutefish-toolkit.so` and its headers under `include/cutefish-toolkit`.
2. Point the build at it if it is not in the system paths:

```sh
export CUTEFISH_TOOLKIT_INCLUDE=/usr/local/include/cutefish-toolkit   # or <checkout>/src
export CUTEFISH_TOOLKIT_LIB=/usr/local/lib
cargo run --example hello
```

Needs a C++20 compiler. Run on a Cutefish session: like the C++ `Application`, `App::new()`
exits the process when no compositor can be reached.

## Design

- **Ownership.** The toolkit owns its views (parent owns child, window owns the root). You build a
  tree in `Root<Column>` / `Root<Row>` and give it to `Window::set_content`. `label()`, `button()`,
  ... return cloneable `Handle`s to change a view later.
- **No dangling handles.** Each tree has a liveness flag, cleared before its views are destroyed;
  a dead handle's methods do nothing.
- **Callbacks.** Rust closures are boxed behind one `Callback` type and called back through
  `std::function` on the UI thread. A panic in a callback aborts the process (unwinding into C++
  is undefined behaviour).
- **Single-threaded.** No type here is `Send`.

## Covered

Everything in the toolkit's public headers, except the few items listed at the end of `PROGRESS.md`
(Skia-only types and a handful of raw-pointer APIs).

| Module | What |
| --- | --- |
| core | `App`, `Window`, `Handle`, `Root`, `Menu` |
| `progress`, `effects` | progress bar, busy indicator; blur, glass, backdrops, tool tips |
| `controls` | labels, buttons, fields, sliders, switches, and the rest of the widgets |
| `containers` | layouts, scroll/list/zoom views, tabs, headers, image views |
| `window` | sizing, state, placement, shortcuts, screens, signals |
| `dialogs`, `popups` | alerts, file choosers, toasts, status items; menu popups, clipboard, drag and drop |
| `theme`, `images`, `painter` | colours, bitmaps and images, paths, gradients, `Painter` |
| `custom` | `CustomView`: your own painting, input, text input and drop target |
| `text` | fonts, metrics, `TextLayout`, `GlyphRenderer`, font files |
| `animation`, `window_controls`, `bubble`, `canvas` | `Animation`, header controls, `BubbleShape`, `Canvas2D` |

See `examples/` for runnable programs (they need a Cutefish Wayland session).
