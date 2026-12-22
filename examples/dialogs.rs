//! Dialogs, a toast and the file chooser. Run on a Cutefish session.

use cutefish_toolkit::*;

fn main() {
    let app = App::new().expect("one application per process");
    let root = Column::new();
    root.margins(16.0, 16.0, 16.0, 16.0);
    root.spacing(8.0);

    let mut window = Window::new(&app);
    window.set_title("Dialogs");
    window.resize(360.0, 240.0);

    let mut confirm = ConfirmDialog::new(&mut window, "Delete file?", "This cannot be undone.");
    confirm.set_destructive(true);
    confirm.set_confirm_text("Delete");
    confirm.on_accepted(|| println!("deleted"));
    let confirm = std::rc::Rc::new(std::cell::RefCell::new(confirm));
    root.button("Confirm...", {
        let confirm = confirm.clone();
        move || confirm.borrow_mut().show()
    });

    let mut chooser = FileChooser::new(Some(&mut window));
    chooser.set_filters(&[FileFilter::from_name_filter("Images (*.png *.jpg)")]);
    chooser.on_accepted(|paths, filter| println!("{paths:?} ({filter})"));
    let chooser = std::rc::Rc::new(std::cell::RefCell::new(chooser));
    root.button("Open file...", {
        let chooser = chooser.clone();
        move || chooser.borrow_mut().open()
    });

    window.set_content(root);
    window.show();
    std::process::exit(app.run());
}
