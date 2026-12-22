<!-- Generated from docs/WIDGETS_GUIDE.src.md and examples/guide.rs by tools/gen_widget_guide.py. Edit those, not this file. -->

# Widget guide

How to use each widget: how to create it, what you can configure, what events it sends. Every code block comes from
`examples/guide.rs`, which is compiled with the crate, so the syntax is current. For the complete method list of any
type, see [WIDGETS.md](WIDGETS.md) (generated from the source).

## Contents

[Basics](#basics) · [Labels](#labels) · [Buttons](#buttons) · [Text input](#text-input) · [Toggles](#toggles) ·
[Sliders and progress](#sliders-and-progress) · [Choices](#choices) · [Layout](#layout) · [Scrolling and lists](#scrolling-and-lists) ·
[Tabs](#tabs) · [Images and icons](#images-and-icons) · [Headers](#headers) · [Windows](#windows) · [Menus](#menus) ·
[Dialogs](#dialogs) · [Effects and tool tips](#effects-and-tool-tips) · [Custom widgets](#custom-widgets)

## Basics

Four patterns cover almost everything.

**1. Create a child: `parent.<widget>(args)`.** Container handles (`Column`, `Row`, `Grid`, the layouts) have one
constructor per widget. It adds the widget as the last child and returns a `Handle`.

```rust
let root = Column::new();                 // a free-standing tree: Root<Column>
let name = root.text_field();             // Handle<TextField>, now a child of root
let row  = root.row();                    // containers nest the same way
row.button("OK", || {});
```

**2. Configure with `set_*`.** Setters take `&self`, so you can clone handles freely and configure them from anywhere.
Getters have no prefix: `text()`, `value()`, `is_checked()`, `current_index()`.

**3. React with `on_*`.** Events take a `'static` closure. Capture clones of the handles you need:

```rust
button.on_click({ let label = label.clone(); move || label.set_text("clicked") });
```

A panic inside a closure aborts the process, so do not `unwrap()` fallible things there.

**4. Hand the tree over.** `window.set_content(root)` transfers ownership to the window; the handles you kept keep working
while the window lives, and become harmless no-ops afterwards.

**Units:** logical pixels. **Colours:** `Color::rgb(0xRRGGBB)` is opaque; `Color(0xAARRGGBB)` has alpha. Options that
default to the theme take `Option<Color>` where `None` means "theme".

**Every widget** also has the common view methods: `fill`, `preferred_size`, `set_enabled`, `set_opacity`,
`set_tool_tip`, `set_focus(FocusReason)`, `set_layout_hints(LayoutHints)`, `request_paint`, `request_layout`, `grab`, and more. See
[Common view methods](WIDGETS.md#common-view-methods).

## Labels

| Widget | Create | Use |
| --- | --- | --- |
| `Label` | `parent.label(text)` | plain text, one font |
| `StyledLabel` | `parent.styled_label(text)` | adds `set_spans` (rich text, links) and `set_style(LabelStyle, Color)` |

Options: `set_font_size`, `set_weight` (CSS-style 100 to 900), `set_font_family`, `set_font_features(&[("tnum", 1)])`,
`set_color(Option<Color>)`, `set_letter_spacing`, `set_text_alignment(TextAlignment::{Left, Center, Right})`,
`set_vertically_centered`, `set_fixed_line_height`.
Wrapping and cutting: `set_wrap(bool)`, `set_wrap_anywhere(bool)`, `set_maximum_line_count(n)`,
`set_elide(Elide::{None, Right, Middle})`. Queries: `line_count()`, `is_elided()`, `shown_text()`, `link_at(point)`.

```rust
fn label_demo(root: &Handle<Column>) {
    let title = root.label("Settings");
    title.set_font_size(20.0);
    title.set_weight(700);                       // CSS-style: 400 normal, 700 bold
    title.set_color(Some(Color::rgb(0x3584e4))); // None = theme text colour
    title.set_text_alignment(TextAlignment::Center);

    let long = root.label("A long paragraph that wraps onto several lines when the window is narrow.");
    long.set_wrap(true);
    long.set_maximum_line_count(2);
    long.set_elide(Elide::Right);                // "..." where it is cut

    // Rich text: runs with their own weight, colour and links.
    let rich = root.styled_label("");
    rich.set_spans(&[
        Span { text: "Read the ".into(), ..Default::default() },
        Span { text: "manual".into(), link: "https://example.org".into(), underline: true, ..Default::default() },
    ]);
}
```

## Buttons

`parent.button(text, on_click)` returns a `Handle<Button>`. `set_text` changes the title, `on_click` replaces the handler.
Related buttons: `round_image_button(icon, size)` (round, theme icon; options for colours, margins, `set_checked`,
`set_highlighted`, `on_clicked`) and `header_button(artwork, size)` for window headers (see [Headers](#headers)).

```rust
fn button_demo(root: &Handle<Column>) {
    let counter = root.label("0");
    let n = std::rc::Rc::new(std::cell::Cell::new(0));
    let button = root.button("Add one", {
        let (counter, n) = (counter.clone(), n.clone());
        move || {
            n.set(n.get() + 1);
            counter.set_text(&n.get().to_string());
        }
    });
    button.set_enabled(true);
    button.set_tool_tip("Increments the counter");
    button.set_text("Add 1");                    // change the title later
}
```

## Text input

| Widget | Create | For |
| --- | --- | --- |
| `TextField` | `parent.text_field()` | one line |
| `SearchField` | `parent.search_field(placeholder)` | a one-line field with a search look; same API as `TextField` plus `set_fill`, `set_glyph_color`, `set_icon_metrics` |
| `TextArea` | `parent.text_area()` | multi-line, wrapping |

Common options: `set_text`, `set_placeholder`, `set_read_only`, `set_font_size`, `set_text_color(Option<Color>)`,
`set_selection_colors(bg, text)`, `set_frame_visible`.
`TextField` and `SearchField` add `set_echo_mode(EchoMode::{Normal, Password})`, `set_input_purpose(TextPurpose::..)`
(helps on-screen keyboards: `Number`, `Email`, `Url`, `Digits`, `Password`), `set_maximum_length`, `set_validator(|&str| bool)`,
`set_right_aligned`, `set_horizontally_centered`, `set_text_margins(left, right)`, `set_password_character`, `set_caret_width`.
`TextArea` adds `set_wrap_mode(WrapMode::{NoWrap, WordWrap, WrapAnywhere, Wrap})`, `set_padding`, `set_horizontal_alignment`.

Editing and selection API on all three: `text()`, `clear()`, `cursor_position()`, `set_cursor_position`, `select(anchor, ..)`,
`select_all()`, `has_selection()`, `selected_text()`, `cut()`, `copy()`, `paste()`, `undo()`, `redo()`, `preedit()` (the
input method's uncommitted text).

Events: `on_text_changed` (any change, including yours), `on_text_edited` (user edits only; fields), `on_accepted` (Return),
`on_editing_finished` (Return or focus lost). `TextArea` has `on_text_changed`.

```rust
fn text_field_demo(root: &Handle<Column>) {
    let name = root.text_field();
    name.set_placeholder("Your name");
    name.set_maximum_length(40);
    name.set_validator(|text| !text.contains('\n'));   // return false to refuse an edit
    name.on_text_changed({ let name = name.clone(); move || println!("now: {}", name.text()) });
    name.on_accepted(|| println!("Return pressed"));

    let password = root.text_field();
    password.set_echo_mode(EchoMode::Password);
    password.set_input_purpose(TextPurpose::Password);

    let search = root.search_field("Search");
    search.on_text_changed(|| {});

    let notes = root.text_area();
    notes.set_wrap_mode(WrapMode::WordWrap);
    notes.set_placeholder("Notes");
    notes.set_text("first line\nsecond line");
}
```

Offsets are UTF-8 bytes.

## Toggles

`CheckBox` (`check_box(text)`), `Switch` (`switch(text)`) and `RadioButton` (`radio_button(text)`) share one API:
`set_checked`, `is_checked`, `set_text`, `text`, `set_padding`, and `on_toggled(|bool|)`, which fires for **user** toggles
(not for your own `set_checked`). Radio buttons only exclude each other once added to the same `RadioGroup`
(`group.add(&button)`, `checked_index()`, `on_changed(|index|)`).

```rust
fn toggles_demo(root: &Handle<Column>) {
    let check = root.check_box("Enable sounds");
    check.set_checked(true);
    check.on_toggled(|on| println!("sounds: {on}"));

    let switch = root.switch("Wi-Fi");
    switch.on_toggled(|on| println!("wifi: {on}"));

    // Radio buttons belong together through a RadioGroup.
    let a = root.radio_button("Small");
    let b = root.radio_button("Large");
    let mut group = RadioGroup::new();
    group.add(&a);
    group.add(&b);
    a.set_checked(true);
    group.on_changed(|index| println!("size {index}"));
}
```

## Sliders and progress

- `Slider` (`slider()`): `set_range(from, to)`, `set_value`, `value`, `set_step_size`, `set_stepped(bool)`,
  `set_snap_mode(SnapMode::{NoSnap, SnapAlways, SnapOnRelease})`, `set_value_tool_tip(|f64| -> String)`, `on_moved`,
  `is_pressed`, `on_pressed_changed`.
- `ProgressBar` (`progress_bar()`): `set_value(0.0..=1.0)`, `set_indeterminate(bool)`.
- `BusyIndicator` (`busy_indicator()`): `set_running(bool)`, `set_duration(Duration)`.
- `ScrollBar` (`scroll_bar(Orientation)`): only needed for custom scrolling; `set_range(viewport, content, position)`,
  `on_position_requested`.

```rust
fn slider_demo(root: &Handle<Column>) {
    let volume = root.slider();
    volume.set_range(0.0, 100.0);
    volume.set_value(40.0);
    volume.set_step_size(5.0);
    volume.set_snap_mode(SnapMode::SnapOnRelease);
    volume.set_value_tool_tip(|v| format!("{v:.0}%"));
    volume.on_moved(|v| println!("volume {v}"));

    let progress = root.progress_bar();
    progress.set_value(0.25);                    // 0.0..=1.0
    let unknown = root.progress_bar();
    unknown.set_indeterminate(true);

    let busy = root.busy_indicator();
    busy.set_running(true);
}
```

## Choices

- `ComboBox` (`combo_box(&[items])`): `set_items`, `items`, `set_current_index`, `current_index`, `current_text`,
  `set_item_icons(&[theme icon names])`, `set_font_preview(bool)`, `set_editable(bool)` with `edit_text`, `set_edit_text`,
  `text_field()` (the inner field), events `on_activated(|index|)`, `on_accepted`, `on_edit_text_changed`, `on_focus_lost`.
- `RowComboBox` (`row_combo_box(&[items])`): the row-style variant used in settings lists; `set_items_with_icons(&[(text, icon)])`,
  `set_display_text`, `on_activated`.
- `SegmentedControl` (`segmented_control(&[items], SegmentedStyle::{Segmented, Tabs})`): `set_current_index(i, animated)`,
  `current_index`, `set_items`, `set_font_size`, `set_track_color`, `on_current_changed`.

```rust
fn choices_demo(root: &Handle<Column>) {
    let combo = root.combo_box(&["Light", "Dark", "Automatic"]);
    combo.set_current_index(2);
    combo.on_activated(|index| println!("chose {index}"));
    println!("{}", combo.current_text());

    let editable = root.combo_box(&["a", "b"]);
    editable.set_editable(true);
    editable.on_edit_text_changed(|| {});

    let segments = root.segmented_control(&["Day", "Week", "Month"], SegmentedStyle::Segmented);
    segments.set_current_index(0, true);         // true = animated
    segments.on_current_changed(|i| println!("segment {i}"));
}
```

## Layout

Stacks: `Column` and `Row` lay children out in one direction. Richer layouts: `Grid` (`grid(columns)`, with
`set_column_spacing`, `set_row_spacing`, `set_grid_margins`), `RowLayout`, `ColumnLayout`, `GridLayout` (cell layouts
with alignment hints), `SidebarDivider` (`sidebar_divider(min, max, default)`, a draggable split with `on_resized`).

Every container handle: `margins(l, t, r, b)`, `spacing(n)`. Every view: `fill(width: bool, height: bool)` (take leftover
space), `preferred_size(w, h)` (negative keeps that axis natural), and `set_layout_hints(LayoutHints { .. })` for the full set: stretch factor, minimum/maximum/preferred size, margins and
`Alignment::{Default, Start, Center, End}` per axis (read the current ones with `layout_hints()`).

```rust
fn layout_demo(root: &Handle<Column>) {
    root.margins(16.0, 16.0, 16.0, 16.0);        // left, top, right, bottom
    root.spacing(8.0);

    let row = root.row();
    row.spacing(6.0);
    let search = row.search_field("Find");
    search.fill(true, false);                    // take the leftover width
    row.button("Go", || {});

    let grid = root.grid(2);                     // two columns
    grid.set_column_spacing(12.0);
    grid.set_row_spacing(6.0);
    grid.label("Name");
    grid.text_field();
    grid.label("Email");
    grid.text_field();

    let box_ = root.label("fixed size");
    box_.preferred_size(200.0, 40.0);            // negative keeps that axis natural
}
```

`Handle::remove` only works on plain layouts (`Column`, `Row`, `Grid`, the cell layouts).

## Scrolling and lists

`ScrollView` wraps one content tree: `set_content(root)`. Policies use `BarPolicy::{AsNeeded, AlwaysOn, AlwaysOff}`.
`container.header_backdrop(&scroll, Edge::Top)` adds a frosted strip over the scroll view's edge (and makes that view impossible to `remove`).

```rust
fn scroll_demo(root: &Handle<Column>) {
    let scroll = root.scroll_view();
    scroll.fill(true, true);
    let content = Column::new();
    for i in 0..50 {
        content.label(&format!("Line {i}"));
    }
    scroll.set_content(content);
}
```

`ListView` is for long lists: rows are created on demand and **recycled**, so `bind` runs again and again for the same row
object with different indexes. Set everything that depends on the index inside `bind`. API: `set_row_count`,
`set_row_height`, `set_row_spacing`, `set_list_margins`, `scroll_to_row`, `row_view(row)`, `row_rect(row)`, `reload()`.

```rust
fn list_demo(root: &Handle<Column>) {
    let names: Vec<String> = (0..10_000).map(|i| format!("Item {i}")).collect();
    let list = root.list_view();
    list.fill(true, true);
    list.set_row_height(32.0);
    list.set_row_count(names.len());
    // `create` makes one reusable row; `bind` fills it for a row index. Rows are recycled
    // while scrolling, so bind must set everything that depends on the index.
    list.set_rows(
        || {
            let row = Row::new();
            row.label("");
            row
        },
        move |row, index| {
            // `row` is the Handle of what create returned
            let _ = (row, &names[index]);
        },
    );
    list.scroll_to_row(500);
    list.reload();                               // after the data changed
}
```

## Tabs

`TabBar` is only the strip; you switch the content yourself in `on_current_changed`. API: `insert_tab(index, title)`,
`remove_tab`, `move_tab`, `set_tab_title`, `set_tab_modified`, `current_index`, `set_current_index`, `count`, and events
`on_current_changed`, `on_close_requested`, `on_move_requested`, `on_detach_requested` (drag a tab out),
`on_rename_requested`, `on_context_menu_requested`.

```rust
fn tabs_demo(root: &Handle<Column>) {
    let tabs = root.tab_bar();
    tabs.insert_tab(0, "Inbox");
    tabs.insert_tab(1, "Sent");
    tabs.set_current_index(0);
    tabs.on_current_changed(|i| println!("tab {i}"));
    tabs.on_close_requested(|i| println!("close {i}"));
}
```

## Images and icons

- `ImageView` (`image_view(path)`): `set_source`, `set_fill_mode(FillMode::{Stretch, PreserveAspectFit, PreserveAspectCrop, Pad})`,
  `set_corner_radius(radius, continuous)`, `set_thumbnail(bool)`, `set_smooth`, `set_mipmap`, `set_quarter_turns`,
  `set_rendering(ImageRendering)`, `status()` and `on_status_changed(|ImageStatus|)` with `Null`, `Loading`, `Ready`, `Error`.
  `set_image(&Image, ratio)` shows an `Image` you made in memory.
- `Icon` (`icon(name, size)`): a theme icon by name; `set_icon_name`, `set_icon_color(Option<Color>)`, `set_size`.
  `Icon::register_glyph` adds your own.
- `ZoomView` (`zoom_view()`): pan and zoom viewer. You prepare the image and tell it what you prepared (`ImageInfo`,
  prepared size, pixel ratio); then `zoom_to_fit`, `zoom_to_actual_size`, `zoom_by`, `zoom_to`, `set_quarter_turns`.

```rust
fn images_demo(root: &Handle<Column>) {
    let photo = root.image_view("/usr/share/backgrounds/photo.jpg");
    photo.set_fill_mode(FillMode::PreserveAspectCrop);
    photo.set_corner_radius(12.0, true);         // true = continuous (squircle) corners
    photo.set_thumbnail(true);                   // decode small, for lists
    photo.on_status_changed(|status| {
        if status == ImageStatus::Error { eprintln!("could not load"); }
    });

    let icon = root.icon("folder", 24.0);        // a theme icon, 24 px
    icon.set_icon_color(Some(Color::rgb(0x888888)));

    let zoom = root.zoom_view();
    // The zoom view shows what your app prepared: tell it the file header's facts and the size
    // (and pixel ratio) the image was prepared at.
    let info = ImageInfo { readable: true, width: 4000, height: 3000, ..Default::default() };
    zoom.set_image("/usr/share/backgrounds/photo.jpg", info, Size { width: 4000.0, height: 3000.0 }, 1.0);
    zoom.zoom_to_fit();
}
```

## Headers

`WindowHeader` (`WindowHeader::new(height)` or `parent.window_header(height)`) is a title bar holding your content next to
the window controls: `set_content(root)`, `set_close_only`, `set_minimize_visible`, `set_maximize_visible`,
`set_button_size`, `set_buttons_centered`, `set_content_under_buttons`, `toggle_maximized`, `leading_inset()` (room the
buttons take). `HeaderButton` (`header_button(artwork, size)`), `HeaderButtonGroup` (`header_button_group()`,
`add_button(glyph, size)`) and `NavigationButtons` (`back()`, `forward()`) build toolbars.

```rust
fn header_demo(window: &mut Window) {
    let header = WindowHeader::new(48.0);        // free-standing; a Root
    header.set_content_under_buttons(false);
    let toolbar = Row::new();
    toolbar.label("Title");
    header.set_content(toolbar);

    let content = Column::new();
    content.add(header);
    window.set_content(content);
}
```

## Windows

`Window::new(&app)`; then `set_title`, `resize`, `set_content`, `show`, shortcuts via `add_shortcut(modifiers, keysym, f)`.
`on_close_requested` makes closing stop quitting the app. Keysyms are xkb values. More: state and placement, `set_transient_parent`,
`popup`, overlays, per-window `set_main_menu`. See [Window](WIDGETS.md#window).

```rust
fn window_demo(app: &App) {
    let mut window = Window::new(app);
    window.set_title("My app");
    window.resize(640.0, 480.0);
    window.set_content({
        let root = Column::new();
        root.label("Hello");
        root
    });
    window.add_shortcut(modifiers::CONTROL, 0x71 /* XKB 'q' */, || quit(0));
    window.show();
}
```

## Menus

`Menu::build(|bar| ...)`. `bar.submenu(name, |m| ...)` nests. Each `m.item(label, action)` returns a builder with `key(char,
modifiers)`, `shortcut_text(..)`, check marks and roles. `app.set_main_menu(menu)` puts it in the Cutefish menu bar. Pop one
up from code with `popup`, `popup_at` or `popup_for(&widget, ..)`.

```rust
fn menu_demo(app: &App) {
    app.set_main_menu(Menu::build(|bar| {
        bar.submenu("File", |file| {
            file.item("Open", || println!("open")).key("O", modifiers::CONTROL);
            file.separator();
            file.item("Quit", || quit(0)).key("Q", modifiers::CONTROL);
        });
        bar.submenu("Edit", |edit| {
            edit.item("Copy", || {}).shortcut_text("Ctrl+C");
        });
    }));
}
```

## Dialogs

`ConfirmDialog::new(window, title, text)`, `AboutDialog::new(window)`, `AlertView`, `DialogWindow::new(window, title, width)`,
`FileChooser::new(Some(window))` (`on_accepted(|paths, filter|)`, `FileFilter`), `Toast::new(window)` with
`show(message, ToastDuration::{Short, Normal, Long, Millis(n)}, Option<(label, action)>)`, and `StatusItem` for the tray.
All of them stop doing anything if their parent window is gone.

```rust
fn dialogs_demo(window: &mut Window) {
    let mut confirm = ConfirmDialog::new(window, "Delete file?", "This cannot be undone.");
    confirm.show();

    let mut chooser = FileChooser::new(Some(window));
    chooser.on_accepted(|paths, filter| println!("{paths:?} via {filter}"));
    chooser.open();

    let mut toast = Toast::new(window);
    toast.show("Saved", ToastDuration::Short, None);
    toast.show("Deleted", ToastDuration::Normal, Some(("Undo", Box::new(|| println!("undo")))));
}
```

## Effects and tool tips

Window blur (`set_background_blur(rect, radius)`), glass (`set_background_glass(GlassMaterial)`), backdrops behind regions
(`Handle::set_backdrop(&[BackdropArea], blur, saturation)`), body shape for rounded or bubble windows
(`set_body_shape`), and `set_tool_tip(text)` on any view.

```rust
fn effects_demo(window: &mut Window, root: &Handle<Column>) {
    window.set_background_blur(Rect::new(0.0, 0.0, 640.0, 480.0), 24.0);
    let tip = root.button("Hover me", || {});
    tip.set_tool_tip("Shown after the pointer rests here");
}
```

## Custom widgets

When no widget fits, implement `CustomView` and draw with a `Painter` (or `Canvas2D` for web-canvas style drawing). See the
[Developer guide](DEVELOPER.md#custom-views-and-drawing) and `examples/custom.rs`.

## Keeping this guide honest

`cargo check --all-targets` compiles every snippet. After changing `examples/guide.rs` or `WIDGETS_GUIDE.src.md`, run

```sh
python3 tools/gen_widget_guide.py     # rebuilds WIDGETS_GUIDE.md
python3 tools/gen_widget_docs.py      # rebuilds WIDGETS.md from the source's doc comments
```
