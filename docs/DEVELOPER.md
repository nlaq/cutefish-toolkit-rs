# Developer guide

This is for people who **use** the crate to write Cutefish apps in Rust, and for people who **extend**
it when the toolkit grows. Part 1 is the user side; part 2 is the maintainer side.

Contents: [Orientation](#orientation) · [Build](#build-and-run) · [The model](#the-model) ·
[Tour](#tour-of-the-api) · [Custom drawing](#custom-views-and-drawing) · [Rules and pitfalls](#rules-and-pitfalls) ·
[Adding a module](#adding-or-changing-a-module) · [Reference tables](#reference) · [Not wrapped](#not-wrapped)

---

## Orientation

`cutefish-toolkit` binds the Cutefish UI toolkit (C++20, Wayland only, Skia) with [`cxx`](https://cxx.rs).
There is no code generation of the safe API: each module has

- a `#[cxx::bridge]` in `src/<mod>.rs` (the unsafe-ish edge),
- C++ free-function shims in `src/<mod>_shim.{h,cc}` (namespace `cutefish_rs_<mod>`),
- a safe Rust API in the same `.rs` file, re-exported from `src/lib.rs`.

```
src/
  lib.rs            App, Window, Handle<K>, Root<K>, Menu, liveness machinery
  geometry.rs       Point, Size, Rect, Margins, Color
  containers.rs     layouts, scroll/list/zoom views, tabs, headers, image views
  controls.rs       labels, buttons, fields, sliders, switches, ...
  window.rs         window sizing/state/placement/shortcuts, App extras (screens, signals)
  dialogs.rs        alerts, confirm/about dialogs, file chooser, toasts, status items
  popups.rs         menu popups, popup windows, clipboard, drag and drop, subsurface
  effects.rs        blur, glass, backdrops, tool tips          progress.rs  progress bar, busy indicator
  theme.rs          Theme, ColorId, accents                    images.rs    Bitmap, Image, Icon, grab
  painter.rs        Path, gradients, Painter, AnimatedImage    custom.rs    CustomView
  text.rs           fonts, TextLayout, GlyphRenderer, font files
  animation.rs  window_controls.rs  bubble.rs  canvas.rs
examples/           hello, effects, controls, containers, dialogs, popups, custom
tools/gen_bridge.py prints bridge declarations from a shim header
PROGRESS.md         what is done, what was skipped and why
MODULES.md          short recipe for a new module
```

## Build and run

1. Build and install the toolkit (it ships `libcutefish-toolkit.so` and headers).
2. Tell Cargo where they are:

```sh
export CUTEFISH_TOOLKIT_INCLUDE=/usr/local/include/cutefish-toolkit   # or <checkout>/src
export CUTEFISH_TOOLKIT_LIB=/usr/local/lib                            # if not on the linker path
cargo run --example hello
```

- `CUTEFISH_TOOLKIT_INCLUDE` defaults to `/usr/include/cutefish-toolkit`.
- A C++20 compiler is required. `build.rs` compiles every shim with `cxx-build`.
- `cargo check --all-targets` compiles the shims too, so it is the fast, complete gate (it needs the headers but not the
  library). Linking and running need `libcutefish-toolkit` and a Cutefish Wayland session: `App::new()` exits the
  process, like the C++ `Application`, when no compositor is reachable.

## The model

### Ownership: who frees what
The toolkit owns its views: a parent owns its children, a window owns its root. Rust never holds an owning pointer to
a live view. It holds:

| Type | Meaning |
| --- | --- |
| `Handle<K>` | non-owning, `Clone`, `!Send`. `K` is a marker (`Column`, `Label`, `Button`, `ScrollView`, `Custom`, ...) that selects which methods exist. |
| `Root<K>` | an **owning** tree that is not in a window yet. Derefs to `Handle<K>`. Dropping it destroys the views. |

You build a `Root`, add children through its handle, then give it to `Window::set_content` (or `Handle::add`, which hands
ownership to the new parent).

### Liveness: why handles cannot dangle
Each tree has an `Alive` node (`Rc`), linked to its parent's. Before the toolkit destroys views, the owner kills the node, so
every `Handle` below it turns into a no-op: methods return defaults and do nothing instead of touching freed memory. A
handle to a view that was removed or replaced is therefore safe to keep, just useless. `Root::adopt` links a tree to its new
owner; `Root::from_view` detaches a view taken from a parent.

Objects that keep a raw `Window*` inside the toolkit (`Animation`, `AnimatedImage`, `Toast`, `Subsurface`, dialogs)
hold the window's `Alive` too. If the window is gone they skip the call, and on drop they leak the C++ object rather than
run a destructor that would touch the dead window.

### Threads
Nothing is `Send`. Everything runs on the thread that created `App`. Never move handles, bitmaps or layouts to another thread.

### Callbacks
Closures are boxed into opaque Rust types, wrapped in a `shared_ptr` on the C++ side (because `std::function` needs
copyable callables) and called back through `extern "Rust"` functions. Each call is wrapped in `catch_unwind`; a panic in
a callback **aborts the process**, because unwinding through C++ is undefined behaviour. Handle errors inside callbacks.

Closures must be `'static`. Capture clones of handles (cheap), not references.

Per-widget usage with examples: [WIDGETS_GUIDE.md](WIDGETS_GUIDE.md). Complete generated method list: [WIDGETS.md](WIDGETS.md).

## Tour of the API

### Hello
```rust
use cutefish_toolkit::*;

fn main() {
    let app = App::new().expect("one application per process");
    let root = Column::new();
    root.margins(16.0, 16.0, 16.0, 16.0);
    root.spacing(8.0);
    let label = root.label("Hello from Rust");
    root.button("Click me", { let label = label.clone(); move || label.set_text("Clicked") });

    let mut window = Window::new(&app);
    window.set_title("Hello");
    window.set_content(root);
    window.show();
    std::process::exit(app.run());
}
```

### Layout
`Column`/`Row` are the simple stacks. `containers` adds `Grid`, `RowLayout`, `ColumnLayout`, `GridLayout`, `ScrollView`
(with `header_backdrop`), `ListView` (a Rust factory makes rows, a Rust callback binds them; rows live as long as the list),
`ZoomView`, `TabBar`, `WindowHeader`, `ImageView`, `IconImage`. Every handle has `fill`, `preferred_size`, `request_layout`,
`request_paint`, focus and visibility methods. Container handles add children with typed constructors
(`root.label`, `root.button`, `root.column_layout()`, `root.zoom_view()`, ...), or `add(Root<C>)` for a tree built apart.

`Handle::remove` only works on plain layouts (Column, Row, Grid and the cell layouts): the toolkit keeps pointers to the
internal children of other views.

### Windows, menus, dialogs, popups
- `Window`: size, state (`WindowStates`), placement, `add_shortcut`, overlay, per-window `set_main_menu`,
  `set_transient_parent`, callbacks such as `on_pointer_pressed`. Getters take `&mut self`.
- `App`: `set_main_menu`, `set_dock_menu`, screens, scale options, activation token, signals, `quit(code)`.
- `Menu::build(|m| { m.item("Copy", || ..).shortcut_text("Ctrl+C"); m.separator(); ... })`, `Menu::edit`, popups via
  `popup`, `popup_at`, `popup_for`. Submenus are built with `m.submenu(..)`. The menu bar shows in the Cutefish menu bar
  automatically through `App::set_main_menu`.
- Dialogs (`AlertView`, `ConfirmDialog`, `AboutDialog`, `FileChooser`, `Toast`, `StatusItem`) hold the parent window's
  liveness and do nothing if it is gone.
- Popups: `Window::popup(parent, placement, grab)`, `DropDownPopup`, `Clipboard`/`MimeData`, `DragSource` +
  `Handle::start_drag` (with `icon`, `icon_scale`), `FileDropArea`, `Subsurface` (raw EGL/Wayland pointers as `usize`).

### Look: effects, theme, images
- Blur, glass, backdrops, tool tips: `Window::set_background_blur`, `set_background_glass`, `Handle::set_backdrop`,
  `set_tool_tip`. `Window::set_body_shape` and the blur shapes take a `Path` or `BubbleShape`.
- `Theme::current()/light()/dark()`, `on_changed`, `ColorId::*.color()`. Widgets take fixed `Color`s; read the theme in
  your own paint code or on `on_changed`.
- `Bitmap` (premultiplied pixels) and `Image` (straight ARGB) are values with `Clone`. `Icon` views, `register_glyph`,
  `Window::set_cursor_image`, `Window::grab`, `Handle::grab`.

### Text
`Font`, `FontMetrics`, `TextLayout` (you create lines: `begin_layout`, `create_line`, `end_layout`, or `layout_all`),
`GlyphRenderer` (terminal-style cell drawing), `font_families`, `read_font_faces`, `FontSample`, `render_font_glyphs`.
All offsets are UTF-8 bytes. Lay out at the window's scale, and draw with a `Painter` or `Canvas2D::draw_text`.

### Animation
```rust
let mut anim = Animation::new(&mut window);
anim.set_duration(std::time::Duration::from_millis(300));
anim.set_easing(Easing::OutCubic);
anim.on_update({ let v = view.clone(); move |t| { /* t in 0..=1 */ v.request_paint(); } });
anim.start();            // keep `anim` alive: dropping it stops it
```
It ticks on the window's frames, so it only runs while the window renders.

## Custom views and drawing

Implement `CustomView` (every method has a default), create it with `Custom::new`, add it, and turn on what it needs:

```rust
struct Dot { at: Option<Point> }
impl CustomView for Dot {
    fn size_hint(&mut self, _me: &Handle<Custom>) -> Size { Size { width: 300.0, height: 200.0 } }
    fn pointer_move(&mut self, me: &Handle<Custom>, e: &PointerEvent) { self.at = Some(e.position); me.request_paint(); }
    fn hover_move(&mut self, me: &Handle<Custom>, e: &PointerEvent) { self.pointer_move(me, e); }
    fn paint(&mut self, _me: &Handle<Custom>, p: &mut Painter) {
        if let Some(a) = self.at { p.fill_ellipse(Rect::new(a.x - 10.0, a.y - 10.0, 20.0, 20.0), Color(0xff3584e4)); }
    }
}
let dot = root.add(Custom::new(Dot { at: None }));
dot.set_accepts_pointer(true);   // also set_accepts_focus, set_accepts_text_input
```

- Events arrive in the view's own coordinates. `modifiers` are masks from `modifiers`. Keys are xkb keysyms.
- Return `true` from `key_press`, `scroll`, `gesture` when you used the event.
- Text input (IME): enable `set_accepts_text_input`, return a `TextInputState` from `text_input_state`, call
  `update_text_input()` when it changes, apply `TextInputEvent` in order: delete around the cursor, commit, then preedit.
- Drop target: `can_drop`, `drag_enter`, `drag_update` (return an accepted `drop_action`), `drag_leave`, `drop`.
  `DropOffer::read(mime, cb)` is async; call it from `drop`, the offer is invalid afterwards.
- **Re-entrancy:** the view lives in a `RefCell`; while one method runs, a nested call into the same view gets the default
  answer. Do not rely on a method calling back into itself.
- `me` is the view's own handle: `request_paint`, `request_layout`, `grab`, and so on.

Drawing layers, from simplest to most general:

| Need | Use |
| --- | --- |
| rectangles, rounded rects, text in a widget style | `Painter` (`fill_rect`, `fill_rounded_rect`, gradients, `stroke_path`) |
| custom shapes | `Path` (+ boolean ops, `stroked`, `transformed`) |
| web-canvas style: transforms, clips, dashes, shadows, groups, blend modes, backdrop blur | `Canvas2D::over_painter(&mut painter)` or `over_bitmap(&mut bitmap)` |
| many identical draws | `RetainedBitmap` (texture kept by a GPU canvas) |
| code editor / terminal text | `TextLayout`, `GlyphRenderer`, `fill_device_rect` |

`Canvas2D` borrows the painter or bitmap, so the borrow checker keeps you from using both at once. Unmatched `save()` and
`begin_group()` calls are closed when the canvas drops; `restore()` and `end_group()` without a match do nothing.

## Rules and pitfalls

1. **`App::new()` once, first.** It returns `None` for a second call. Set `set_text_configuration_file` before it.
2. **Keep `Window`, `Animation`, `AnimatedImage`, `Toast` values alive** as long as you want them; dropping destroys or stops them.
3. **Do not hold a `Painter` or `DropOffer` past the call that gave it.** Both borrow toolkit state.
4. **A panic in a callback aborts.** Return errors, do not unwrap in callbacks.
5. **Handles after removal are inert.** Methods return defaults; use `is_alive`-style checks only if you must branch.
6. **`remove` is limited** to plain layouts (see Layout). Replace content with `set_content` on views designed for it.
7. **Rows of a `ListView` are recycled.** Bind everything in the bind callback; do not cache per-row handles.
8. **Units** are logical pixels everywhere except where named: `fill_device_rect`, `GlyphRenderer`, `Bitmap`.
9. **Wayland only.** Features the compositor lacks (for example starting a drag) report `false` rather than failing.
10. **Colours** are `0xAARRGGBB` straight alpha in `Color`; `ColorF` is floating point, not premultiplied.

## Adding or changing a module

Use `src/progress.rs` + `progress_shim.*` as the smallest complete example.

1. Read the C++ header. Note which pointers the toolkit keeps (raw `Window*`, callbacks that outlive the call) because those decide
   the liveness story.
2. Write `src/<mod>_shim.h/.cc` in namespace `cutefish_rs_<mod>`: free functions taking `T&`/`const T&`, scalars, `rust::Str`,
   `rust::Slice`, `rust::Vec`, `rust::Box<Callback>`, `std::unique_ptr<T>`. Forward-declare shared structs (`struct FontData;`)
   in the header; include `cutefish-toolkit/src/<mod>.rs.h` in the `.cc`.
3. Write `src/<mod>.rs`: `#[cxx::bridge(namespace = "cutefish_rs_<mod>")]` with `extern "Rust"` callback types and
   `unsafe extern "C++"` declarations. `T&` becomes `Pin<&mut T>`; raw-pointer returns become `unsafe fn`.
   `tools/gen_bridge.py src/<mod>_shim.h` prints starting declarations (it does not handle out-parameters; it emits `&[T]` for
   mutable slices, change to `&mut [T]`).
4. Alias types from other bridges with `#[namespace = "cutefish::ui"] type View = crate::ffi::View;`. The other bridge's `ffi`
   module must be `pub(crate)`.
5. Wrap safely. Take `&mut self` where the C++ call mutates through `Window`. Wrap callbacks in a `guard()` (catch_unwind + abort).
6. Wire up: `mod <mod>; pub use <mod>::*;` in `lib.rs`; add the `.rs` and `_shim.cc` to `BRIDGES` and `SHIMS` in `build.rs`.
7. `cargo check --all-targets`, then commit and record the module in `PROGRESS.md`.

Conventions that keep the crate compiling:

- Shared handle methods use `impl_handle!([Kinds] { ... })` from `lib.rs`; blanket `impl<K: Trait> Handle<K>` blocks overlap.
- Method names must be unique across `impl<K> Handle<K>` and every per-kind impl. Past collisions were renamed (`layout_height_for_width`,
  `set_icon_name`, `box_spacing`).
- Glob re-exports collide silently into warnings: before adding a public type, `grep` for the name (we hit `TextPurpose`, `ArrowEdge`).
- Each module defines its own small `int_enum!`/`plain_enum!` macro and callback structs; keep callback structs `pub(crate)`.
- A toolkit signal subscription is stored in a file-level `cutefish::base::Subscription` global (weak slots, safe at exit).
- Objects that capture a `Window*` hold `window.alive.clone()` and `mem::forget` the C++ object on drop if it is dead.
- `Handle::child` needs a turbofish when the result is used before its type is known.

## Reference

Environment variables: `CUTEFISH_TOOLKIT_INCLUDE`, `CUTEFISH_TOOLKIT_LIB`.

Examples: `cargo run --example <hello|effects|controls|containers|dialogs|popups|custom>`.

Key lifetimes at a glance:

| Value | Dies when | If its window is gone |
| --- | --- | --- |
| `Handle<K>` | never owns anything | methods are no-ops |
| `Root<K>` | dropped before adoption | n/a |
| `Animation`, `AnimatedImage`, `Toast`, `Subsurface` | dropped | skipped, C++ object leaked |
| `Painter<'a>`, `DropOffer<'a>`, `Canvas2D<'a>` | end of the borrow | n/a |
| `Bitmap`, `Image`, `Path`, `RetainedBitmap`, `DmaBufImage` | dropped | independent of windows |

## Not wrapped

Left out on purpose; see `PROGRESS.md`:

- `layer.h`, `masked_layer.h`, `text_context.h`: they expose Skia types only.
- `Menu::submenu(index)`: needs a borrowed-menu type.
- `DragSource::attachedWindow` and `context`: the toolkit keeps raw pointers across the drag.

Also: the crate has been compile-checked, not run against a live Cutefish session. Expect to find behavioural bugs in the first
real runs, especially in custom-view input and drag and drop.
