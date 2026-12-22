//! A custom view: a dot that follows the pointer. Run on a Cutefish session.

use cutefish_toolkit::*;

struct Dot {
    at: Option<Point>,
    pressed: bool,
}

impl CustomView for Dot {
    fn size_hint(&mut self, _me: &Handle<Custom>) -> Size {
        Size { width: 300.0, height: 200.0 }
    }
    fn pointer_move(&mut self, me: &Handle<Custom>, e: &PointerEvent) {
        self.at = Some(e.position);
        me.request_paint();
    }
    fn hover_move(&mut self, me: &Handle<Custom>, e: &PointerEvent) {
        self.pointer_move(me, e);
    }
    fn pointer_press(&mut self, me: &Handle<Custom>, _e: &PointerEvent) {
        self.pressed = true;
        me.request_paint();
    }
    fn pointer_release(&mut self, me: &Handle<Custom>, _e: &PointerEvent) {
        self.pressed = false;
        me.request_paint();
    }
    fn paint(&mut self, _me: &Handle<Custom>, p: &mut Painter) {
        if let Some(at) = self.at {
            let r = if self.pressed { 24.0 } else { 12.0 };
            p.fill_ellipse(Rect::new(at.x - r, at.y - r, 2.0 * r, 2.0 * r), Color(0xff3584e4));
        }
    }
}

fn main() {
    let app = App::new().expect("one application per process");
    let root = Column::new();
    let dot = root.add(Custom::new(Dot { at: None, pressed: false }));
    dot.set_accepts_pointer(true);

    let mut window = Window::new(&app);
    window.set_title("Custom view");
    window.set_content(root);
    window.show();
    std::process::exit(app.run());
}
