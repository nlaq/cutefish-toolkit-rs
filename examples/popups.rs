//! A popup menu, a drop-down, the clipboard and a file drop area. Run on a Cutefish session.

use cutefish_toolkit::*;

fn main() {
    let app = App::new().expect("one application per process");
    let root = Column::new();
    root.margins(16.0, 16.0, 16.0, 16.0);
    root.spacing(8.0);

    let menu = std::rc::Rc::new(std::cell::RefCell::new(Menu::build(|m| {
        m.item("Copy", || Clipboard::set_text("hello", ClipboardMode::Clipboard)).shortcut_text("Ctrl+C");
        m.separator();
        m.item("Paste", || Clipboard::request_text(ClipboardMode::Clipboard, |t| println!("pasted {t}")));
    })));
    let button = root.button("Menu", || {});
    button.on_click({
        let (menu, button) = (menu.clone(), button.clone());
        move || menu.borrow_mut().popup_for(&button, 3.0, None, false)
    });

    let drop = root.file_drop_area();
    drop.set_action(drop_action::COPY);
    drop.on_dropped(|urls| println!("dropped {urls:?}"));
    drop.preferred_size(280.0, 80.0);
    root.label("Drop files on the area above");

    let mut window = Window::new(&app);
    window.set_title("Popups");
    window.resize(320.0, 240.0);
    window.set_content(root);
    window.show();
    std::process::exit(app.run());
}
