//! Every snippet in docs/WIDGETS_GUIDE.md lives here and is compiled by `cargo check --all-targets`,
//! so the guide's syntax cannot rot. Regions between `// region: name` and `// endregion` are
//! pasted into the guide by tools/gen_widget_guide.py. The program itself just shows a few widgets.
#![allow(dead_code, unused_variables)]

use cutefish_toolkit::*;

// region: label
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
// endregion

// region: button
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
// endregion

// region: text_field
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
// endregion

// region: toggles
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
// endregion

// region: slider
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
// endregion

// region: choices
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
// endregion

// region: layout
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
// endregion

// region: scroll
fn scroll_demo(root: &Handle<Column>) {
    let scroll = root.scroll_view();
    scroll.fill(true, true);
    let content = Column::new();
    for i in 0..50 {
        content.label(&format!("Line {i}"));
    }
    scroll.set_content(content);
}
// endregion

// region: list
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
// endregion

// region: tabs
fn tabs_demo(root: &Handle<Column>) {
    let tabs = root.tab_bar();
    tabs.insert_tab(0, "Inbox");
    tabs.insert_tab(1, "Sent");
    tabs.set_current_index(0);
    tabs.on_current_changed(|i| println!("tab {i}"));
    tabs.on_close_requested(|i| println!("close {i}"));
}
// endregion

// region: images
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
// endregion

// region: headers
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
// endregion

// region: window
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
// endregion

// region: menu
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
// endregion

// region: dialogs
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
// endregion

// region: effects
fn effects_demo(window: &mut Window, root: &Handle<Column>) {
    window.set_background_blur(Rect::new(0.0, 0.0, 640.0, 480.0), 24.0);
    let tip = root.button("Hover me", || {});
    tip.set_tool_tip("Shown after the pointer rests here");
}
// endregion

fn main() {
    let app = App::new().expect("one application per process");
    let root = Column::new();
    root.margins(16.0, 16.0, 16.0, 16.0);
    root.spacing(8.0);
    label_demo(&root);
    button_demo(&root);
    toggles_demo(&root);
    slider_demo(&root);
    choices_demo(&root);
    let mut window = Window::new(&app);
    window.set_title("Widget guide");
    window.set_content(root);
    window.show();
    std::process::exit(app.run());
}
