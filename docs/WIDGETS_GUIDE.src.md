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

{{snippet label}}

## Buttons

`parent.button(text, on_click)` returns a `Handle<Button>`. `set_text` changes the title, `on_click` replaces the handler.
Related buttons: `round_image_button(icon, size)` (round, theme icon; options for colours, margins, `set_checked`,
`set_highlighted`, `on_clicked`) and `header_button(artwork, size)` for window headers (see [Headers](#headers)).

{{snippet button}}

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

{{snippet text_field}}

Offsets are UTF-8 bytes.

## Toggles

`CheckBox` (`check_box(text)`), `Switch` (`switch(text)`) and `RadioButton` (`radio_button(text)`) share one API:
`set_checked`, `is_checked`, `set_text`, `text`, `set_padding`, and `on_toggled(|bool|)`, which fires for **user** toggles
(not for your own `set_checked`). Radio buttons only exclude each other once added to the same `RadioGroup`
(`group.add(&button)`, `checked_index()`, `on_changed(|index|)`).

{{snippet toggles}}

## Sliders and progress

- `Slider` (`slider()`): `set_range(from, to)`, `set_value`, `value`, `set_step_size`, `set_stepped(bool)`,
  `set_snap_mode(SnapMode::{NoSnap, SnapAlways, SnapOnRelease})`, `set_value_tool_tip(|f64| -> String)`, `on_moved`,
  `is_pressed`, `on_pressed_changed`.
- `ProgressBar` (`progress_bar()`): `set_value(0.0..=1.0)`, `set_indeterminate(bool)`.
- `BusyIndicator` (`busy_indicator()`): `set_running(bool)`, `set_duration(Duration)`.
- `ScrollBar` (`scroll_bar(Orientation)`): only needed for custom scrolling; `set_range(viewport, content, position)`,
  `on_position_requested`.

{{snippet slider}}

## Choices

- `ComboBox` (`combo_box(&[items])`): `set_items`, `items`, `set_current_index`, `current_index`, `current_text`,
  `set_item_icons(&[theme icon names])`, `set_font_preview(bool)`, `set_editable(bool)` with `edit_text`, `set_edit_text`,
  `text_field()` (the inner field), events `on_activated(|index|)`, `on_accepted`, `on_edit_text_changed`, `on_focus_lost`.
- `RowComboBox` (`row_combo_box(&[items])`): the row-style variant used in settings lists; `set_items_with_icons(&[(text, icon)])`,
  `set_display_text`, `on_activated`.
- `SegmentedControl` (`segmented_control(&[items], SegmentedStyle::{Segmented, Tabs})`): `set_current_index(i, animated)`,
  `current_index`, `set_items`, `set_font_size`, `set_track_color`, `on_current_changed`.

{{snippet choices}}

## Layout

Stacks: `Column` and `Row` lay children out in one direction. Richer layouts: `Grid` (`grid(columns)`, with
`set_column_spacing`, `set_row_spacing`, `set_grid_margins`), `RowLayout`, `ColumnLayout`, `GridLayout` (cell layouts
with alignment hints), `SidebarDivider` (`sidebar_divider(min, max, default)`, a draggable split with `on_resized`).

Every container handle: `margins(l, t, r, b)`, `spacing(n)`. Every view: `fill(width: bool, height: bool)` (take leftover
space), `preferred_size(w, h)` (negative keeps that axis natural), and `set_layout_hints(LayoutHints { .. })` for the full set: stretch factor, minimum/maximum/preferred size, margins and
`Alignment::{Default, Start, Center, End}` per axis (read the current ones with `layout_hints()`).

{{snippet layout}}

`Handle::remove` only works on plain layouts (`Column`, `Row`, `Grid`, the cell layouts).

## Scrolling and lists

`ScrollView` wraps one content tree: `set_content(root)`. Policies use `BarPolicy::{AsNeeded, AlwaysOn, AlwaysOff}`.
`container.header_backdrop(&scroll, Edge::Top)` adds a frosted strip over the scroll view's edge (and makes that view impossible to `remove`).

{{snippet scroll}}

`ListView` is for long lists: rows are created on demand and **recycled**, so `bind` runs again and again for the same row
object with different indexes. Set everything that depends on the index inside `bind`. API: `set_row_count`,
`set_row_height`, `set_row_spacing`, `set_list_margins`, `scroll_to_row`, `row_view(row)`, `row_rect(row)`, `reload()`.

{{snippet list}}

## Tabs

`TabBar` is only the strip; you switch the content yourself in `on_current_changed`. API: `insert_tab(index, title)`,
`remove_tab`, `move_tab`, `set_tab_title`, `set_tab_modified`, `current_index`, `set_current_index`, `count`, and events
`on_current_changed`, `on_close_requested`, `on_move_requested`, `on_detach_requested` (drag a tab out),
`on_rename_requested`, `on_context_menu_requested`.

{{snippet tabs}}

## Images and icons

- `ImageView` (`image_view(path)`): `set_source`, `set_fill_mode(FillMode::{Stretch, PreserveAspectFit, PreserveAspectCrop, Pad})`,
  `set_corner_radius(radius, continuous)`, `set_thumbnail(bool)`, `set_smooth`, `set_mipmap`, `set_quarter_turns`,
  `set_rendering(ImageRendering)`, `status()` and `on_status_changed(|ImageStatus|)` with `Null`, `Loading`, `Ready`, `Error`.
  `set_image(&Image, ratio)` shows an `Image` you made in memory.
- `Icon` (`icon(name, size)`): a theme icon by name; `set_icon_name`, `set_icon_color(Option<Color>)`, `set_size`.
  `Icon::register_glyph` adds your own.
- `ZoomView` (`zoom_view()`): pan and zoom viewer. You prepare the image and tell it what you prepared (`ImageInfo`,
  prepared size, pixel ratio); then `zoom_to_fit`, `zoom_to_actual_size`, `zoom_by`, `zoom_to`, `set_quarter_turns`.

{{snippet images}}

## Headers

`WindowHeader` (`WindowHeader::new(height)` or `parent.window_header(height)`) is a title bar holding your content next to
the window controls: `set_content(root)`, `set_close_only`, `set_minimize_visible`, `set_maximize_visible`,
`set_button_size`, `set_buttons_centered`, `set_content_under_buttons`, `toggle_maximized`, `leading_inset()` (room the
buttons take). `HeaderButton` (`header_button(artwork, size)`), `HeaderButtonGroup` (`header_button_group()`,
`add_button(glyph, size)`) and `NavigationButtons` (`back()`, `forward()`) build toolbars.

{{snippet headers}}

## Windows

`Window::new(&app)`; then `set_title`, `resize`, `set_content`, `show`, shortcuts via `add_shortcut(modifiers, keysym, f)`.
`on_close_requested` makes closing stop quitting the app. Keysyms are xkb values. More: state and placement, `set_transient_parent`,
`popup`, overlays, per-window `set_main_menu`. See [Window](WIDGETS.md#window).

{{snippet window}}

## Menus

`Menu::build(|bar| ...)`. `bar.submenu(name, |m| ...)` nests. Each `m.item(label, action)` returns a builder with `key(char,
modifiers)`, `shortcut_text(..)`, check marks and roles. `app.set_main_menu(menu)` puts it in the Cutefish menu bar. Pop one
up from code with `popup`, `popup_at` or `popup_for(&widget, ..)`.

{{snippet menu}}

## Dialogs

`ConfirmDialog::new(window, title, text)`, `AboutDialog::new(window)`, `AlertView`, `DialogWindow::new(window, title, width)`,
`FileChooser::new(Some(window))` (`on_accepted(|paths, filter|)`, `FileFilter`), `Toast::new(window)` with
`show(message, ToastDuration::{Short, Normal, Long, Millis(n)}, Option<(label, action)>)`, and `StatusItem` for the tray.
All of them stop doing anything if their parent window is gone.

{{snippet dialogs}}

## Effects and tool tips

Window blur (`set_background_blur(rect, radius)`), glass (`set_background_glass(GlassMaterial)`), backdrops behind regions
(`Handle::set_backdrop(&[BackdropArea], blur, saturation)`), body shape for rounded or bubble windows
(`set_body_shape`), and `set_tool_tip(text)` on any view.

{{snippet effects}}

## Custom widgets

When no widget fits, implement `CustomView` and draw with a `Painter` (or `Canvas2D` for web-canvas style drawing). See the
[Developer guide](DEVELOPER.md#custom-views-and-drawing) and `examples/custom.rs`.

## Keeping this guide honest

`cargo check --all-targets` compiles every snippet. After changing `examples/guide.rs` or `WIDGETS_GUIDE.src.md`, run

```sh
python3 tools/gen_widget_guide.py     # rebuilds WIDGETS_GUIDE.md
python3 tools/gen_widget_docs.py      # rebuilds WIDGETS.md from the source's doc comments
```
