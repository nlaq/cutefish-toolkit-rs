//! `CUTEFISH_TOOLKIT_INCLUDE=/path/to/cutefish-toolkit/src cargo run --example hello`
//! on a Cutefish session.

use std::cell::Cell;
use std::rc::Rc;

use cutefish_toolkit::{modifiers, quit, App, Column, Menu, Window};

fn main() {
    let app = App::new().expect("one application per process");
    app.set_application_id("org.example.hello");

    let root = Column::new();
    root.margins(24.0, 24.0, 24.0, 24.0);
    root.spacing(12.0);

    let title = root.label("Hello from Rust");
    title.set_font_size(20.0);
    title.set_weight(600);

    let status = root.label("No clicks yet");
    let count = Rc::new(Cell::new(0u32));
    root.button("Click me", {
        let status = status.clone();
        move || {
            count.set(count.get() + 1);
            status.set_text(&format!("Clicked {} times", count.get()));
        }
    });

    let mut window = Window::new(&app);
    window.set_title("Hello");
    window.resize(360.0, 220.0);
    window.set_content(root);
    window.show();

    // Shown in the Cutefish menu bar while the window is active.
    app.set_main_menu(Menu::build(|bar| {
        bar.submenu("File", |file| {
            file.item("Quit", || quit(0)).key("Q", modifiers::CONTROL);
        });
    }));

    std::process::exit(app.run());
}
