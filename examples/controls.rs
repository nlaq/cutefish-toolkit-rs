//! A form with the common controls. Run on a Cutefish session.

use cutefish_toolkit::*;

fn main() {
    let app = App::new().expect("one application per process");

    let root = Column::new();
    root.margins(24.0, 24.0, 24.0, 24.0);
    root.spacing(10.0);

    let name = root.text_field();
    name.set_placeholder("Your name");
    let status = root.label("");
    name.on_text_changed({
        let (name, status) = (name.clone(), status.clone());
        move || status.set_text(&format!("Hello, {}", name.text()))
    });

    let search = root.search_field("Search");
    search.on_accepted(|| println!("search accepted"));

    root.check_box("Subscribe").on_toggled(|on| println!("subscribe: {on}"));
    root.switch("Dark mode").on_toggled(|on| println!("dark: {on}"));

    let mut group = RadioGroup::new();
    for text in ["Small", "Medium", "Large"] {
        group.add(&root.radio_button(text));
    }
    group.on_changed(|i| println!("size index {i}"));

    let slider = root.slider();
    slider.set_range(0.0, 100.0);
    slider.set_value_tool_tip(|v| format!("{v:.0}%"));
    root.segmented_control(&["Day", "Week", "Month"], SegmentedStyle::Segmented)
        .on_current_changed(|i| println!("segment {i}"));
    root.combo_box(&["One", "Two", "Three"]).on_activated(|i| println!("combo {i}"));

    let area = root.text_area();
    area.set_placeholder("Notes");
    area.set_wrap_mode(WrapMode::WordWrap);

    let mut window = Window::new(&app);
    window.set_title("Controls");
    window.resize(420.0, 560.0);
    window.set_content(root);
    window.show();
    // Keep the radio group alive for as long as the window.
    std::process::exit({
        let code = app.run();
        drop(group);
        code
    });
}
