# Progress (resume from here)

Environment each session needs:
- toolkit source unzipped (headers in `<toolkit>/src`), then
  `export CUTEFISH_TOOLKIT_INCLUDE=<toolkit>/src`; `cargo check --all-targets` must be clean.
- Pattern for a module: see MODULES.md and src/effects.rs (+ effects_shim.*).

Done (each is a git commit):
- core: App, Window, Column/Row, Label, Button, Menu, liveness tree, geometry types
- progress: ProgressBar, BusyIndicator
- effects: window blur/glass/subsurface blur, backdrops, tool tips
- controls: StyledLabel + full Label, TextField/SearchField/TextArea, CheckBox/RadioButton/Switch +
  RadioGroup, Slider, SegmentedControl, ComboBox/RowComboBox, ScrollBar, RoundImageButton,
  HeaderButton(+Group, NavigationButtons). Skipped: EditableText (internal editing model, used
  through TextField/TextArea).

- containers: View base API, Grid/RowLayout/ColumnLayout/GridLayout, ScrollView, ListView (rows
  made by a Rust factory, owned by the list), HeaderBackdrop, SidebarDivider, TabBar, WindowHeader,
  ImageView, IconImage, ZoomView. Children can only be removed from plain layouts (`Handle::remove`).

- window: rest of Window (sizing, state, placement, shortcuts, overlay, callbacks, per-window main
  menu) and App (screens, scale options, dock menu, activation token, send_key, language).
  Skipped as host/test internals: prepare-frame handler, setScale, setScreenSize, pointer-moved hook,
  Window popup constructors (popups module), body shape / cursor image / grab (need Path/Bitmap: graphics).
- dialogs: DialogWindow, ConfirmDialog, AboutDialog, FileChooser, Toast, StatusItem, DialogButton,
  AlertView, PopupPlacement struct. Dialogs hold the parent window's liveness.

- popups: Menu popups (popup/popup_at/popup_for, arrow, drop-down style, per-item setters, callbacks,
  `Menu::edit`), popup windows (`Window::popup`), DropDownPopup, Clipboard + MimeData, drag source
  (`Handle::start_drag`, no drag image yet), FileDropArea, Subsurface (raw EGL/Wayland pointers as usize).
  Receiving arbitrary drops needs a custom view: graphics module (`RustView`). Skipped: PopupGlass (internal),
  Menu::submenu(index) accessor.

- graphics step 1, theme: Theme (get/set/on_changed), ColorId (75 ids, `.color()`), accent colours.
  Widgets still take fixed `Color`s, not theme-linked recipes (possible follow-up: a `ColorSource` type).

- graphics step 2, images: Bitmap, Image (values with clone), Icon view + register_glyph, ImageView::set_image.
  AnimatedImage waits for the Painter (its draw); dated_icon is Skia-internal (skipped).

- graphics step 3, painter: Path (+ boolean ops, stroke, flatten), LinearGradient, Painter (all of the
  public API except the Skia-typed overloads), AnimatedImage, Window::set_body_shape and blur shapes.

- graphics step 4, custom view: `CustomView` trait (paint, layout, size hints, pointer/hover/key/scroll/gesture,
  text input, drag-and-drop target with `DropOffer`), `Custom::new(impl CustomView) -> Root<Custom>`,
  `set_accepts_pointer/focus/text_input`. Re-entrant calls into the same view get defaults (RefCell try_borrow_mut).
  `Painter::new` is now used. Example: examples/custom.rs.

- graphics step 5, text: Font, FontMetrics, TextLayout (+TextFormat, LayoutLine), GlyphRenderer, fill_device_rect,
  font_families, font files (FontFace, FontSample, render_font_glyphs), set_text_configuration_file.
  Skipped: TextContext (its header exposes Skia types).

- graphics step 6, animation + window_controls: `Animation` (easing, loops, alternate, on_update/on_finished;
  holds its window's liveness), `ControlState`/`paint_control`/`render_control` and the sizing constants.

- graphics step 7, bubble: `BubbleShape` (body rect, arrow, path) and `uses_command_keys()`.
  Skipped on purpose: layer.h and masked_layer.h (Skia types only), text_context.h (Skia types).

- graphics step 8, canvas: `Canvas2D` over a painter or a bitmap (transform, clips, colours, lines, dashes, shadows,
  gradients, bitmaps, backdrop blur, groups, text), `RetainedBitmap`, `DmaBufImage`. Open saves/groups are closed on drop.

- leftovers done: drag icon (`DragSource::icon`), `Window::set_cursor_image`, `Window::grab`, `Handle::grab`.

Not wrapped, on purpose: layer.h / masked_layer.h / text_context.h (Skia types only), `Menu::submenu(index)`
(needs a borrowed-menu type), drag `attachedWindow` (raw Window* kept across the drag; unsafe to expose),
`DragSource::context`. There is no `ColorSource` in the toolkit, so nothing to wrap.
Remaining housekeeping: README refresh and re-delivery of the zip.

Notes learned: tools/gen_bridge.py src/<mod>_shim.h prints the bridge declarations;  cxx shared structs work (see SpanData); blanket `impl<K: Trait> Handle<K>` blocks
overlap with `impl<K: Container>`, so shared methods use the `impl_handle!` macro in controls.rs;
`self.child(..)` needs a turbofish (`child::<Marker>`) when the result is used before being typed.
The bridge declarations in controls.rs were generated from controls_shim.h by a script; a
future module can write them by hand.
