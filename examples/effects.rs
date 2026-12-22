//! A frosted-glass window with tool tips. Run on a Cutefish session.

use cutefish_toolkit::*;

fn main() {
    let app = App::new().expect("one application per process");

    let root = Column::new();
    root.margins(24.0, 24.0, 24.0, 24.0);
    root.spacing(12.0);
    let title = root.label("Glass");
    title.set_font_size(20.0);
    title.set_tool_tip("Hover tool tips wait until the pointer rests");
    let b = root.button("Quit", || quit(0));
    b.set_tool_tip("Closes the application");

    let mut window = Window::new(&app);
    window.set_title("Effects");
    window.resize(360.0, 200.0);
    window.set_content(root);
    window.set_background_color(Color::rgba(255, 255, 255, 40));
    window.set_background_blur(Rect::new(0.0, 0.0, 360.0, 200.0), 16.0);
    if window.background_glass_available() {
        window.set_background_glass(GlassMaterial { tint: [1.0, 1.0, 1.0, 0.2], ..Default::default() });
    }
    window.show();

    std::process::exit(app.run());
}
