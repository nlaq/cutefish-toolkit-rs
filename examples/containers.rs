//! A list, tabs, a grid and a scrolling column. Run on a Cutefish session.

use cutefish_toolkit::*;

fn main() {
    let app = App::new().expect("one application per process");

    let root = Column::new();
    root.margins(12.0, 12.0, 12.0, 12.0);
    root.spacing(8.0);

    let tabs = root.tab_bar();
    for (i, title) in ["One", "Two", "Three"].iter().enumerate() {
        tabs.insert_tab(i as i32, title);
    }
    tabs.on_close_requested({
        let tabs = tabs.clone();
        move |i| tabs.remove_tab(i)
    });

    let grid = root.grid(2);
    grid.set_column_spacing(8.0);
    grid.label("Name");
    grid.label("Value");

    let list = root.list_view();
    list.fill(true, true);
    list.set_row_height(28.0);
    list.set_row_count(1000);
    list.set_rows(
        || {
            let row = Row::new();
            row.label("");
            row
        },
        |row, index| {
            if let Some(label) = row.child_at(0) {
                let _ = label;
            }
            row.set_name(&format!("row {index}"));
        },
    );

    let scroll = root.scroll_view();
    let content = scroll.set_content(Column::new());
    content.label("Scrolled content");
    root.header_backdrop(&scroll, Edge::Top);

    let mut window = Window::new(&app);
    window.set_title("Containers");
    window.resize(480.0, 600.0);
    window.set_content(root);
    window.show();
    std::process::exit(app.run());
}
