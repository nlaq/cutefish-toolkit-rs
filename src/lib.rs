//! Rust bindings for the [Cutefish toolkit](https://github.com/cutefishos), the C++20
//! Wayland/Skia UI toolkit of the Cutefish desktop.
//!
//! ```no_run
//! use cutefish_toolkit::{modifiers, App, Column, Menu, Window};
//!
//! let app = App::new().expect("one application per process");
//!
//! let root = Column::new();
//! root.margins(16.0, 16.0, 16.0, 16.0);
//! root.spacing(8.0);
//! let label = root.label("Hello from Rust");
//! root.button("Click me", move || label.set_text("Clicked"));
//!
//! let mut window = Window::new(&app);
//! window.set_title("Hello");
//! window.resize(360.0, 200.0);
//! window.set_content(root);
//! window.show();
//!
//! app.set_main_menu(Menu::build(|bar| {
//!     bar.submenu("File", |file| {
//!         file.item("Quit", || cutefish_toolkit::quit(0)).key("Q", modifiers::CONTROL);
//!     });
//! }));
//! std::process::exit(app.run());
//! ```
//!
//! # Model
//!
//! The toolkit owns its views: a view belongs to its parent, and the root view to the window.
//! Here you *build* a tree with [`Column`]/[`Row`] and hand it to [`Window::set_content`].
//! What `label()`, `button()` and friends return is a cheap, cloneable [`Handle`] you can keep in
//! closures to change the view later. A handle never dangles: once its window (or an unused
//! tree) is gone, its methods quietly do nothing.
//!
//! Everything is single-threaded: the toolkit runs its event loop on the thread that calls
//! [`App::run`], and every callback runs there. None of these types are `Send`.

use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::ops::Deref;
use std::pin::Pin;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

use cxx::UniquePtr;

/// Defines the same methods on several handle kinds (a blanket impl over a trait would be
/// rejected as overlapping with the container constructors).
macro_rules! impl_handle {
    ([$($k:ty),+ $(,)?] $body:tt) => {
        $(impl_handle!(@one $k $body);)+
    };
    (@one $k:ty { $($body:tt)* }) => {
        impl Handle<$k> { $($body)* }
    };
}

mod animation;
mod bubble;
mod canvas;
mod containers;
mod custom;
mod controls;
mod dialogs;
mod effects;
mod window;
mod window_controls;
mod geometry;
mod images;
mod painter;
mod popups;
mod progress;
mod text;
mod theme;
pub use animation::*;
pub use bubble::*;
pub use canvas::*;
pub use containers::*;
pub use custom::*;
pub use controls::*;
pub use dialogs::*;
pub use effects::*;
pub use geometry::*;
pub use images::*;
pub use painter::*;
pub use popups::*;
pub use progress::*;
pub use text::*;
pub use theme::*;
pub use window::*;
pub use window_controls::*;

#[cxx::bridge(namespace = "cutefish_rs")]
pub(crate) mod ffi {
    extern "Rust" {
        type Callback;
        fn call_callback(callback: &mut Callback);
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/shim.h");

        #[namespace = "cutefish::ui"]
        type Application;
        #[namespace = "cutefish::ui"]
        type Window;
        #[namespace = "cutefish::ui"]
        type View;
        #[namespace = "cutefish::ui"]
        type Menu;

        fn app_new(args: Vec<String>) -> UniquePtr<Application>;
        fn app_run(app: Pin<&mut Application>) -> i32;
        fn app_quit(code: i32);
        fn app_set_application_id(app: Pin<&mut Application>, id: &str);
        fn app_set_main_menu(app: Pin<&mut Application>, menu: Pin<&mut Menu>);

        fn window_new() -> UniquePtr<Window>;
        fn window_set_title(window: Pin<&mut Window>, title: &str);
        fn window_resize(window: Pin<&mut Window>, width: f64, height: f64);
        fn window_set_minimum_size(window: Pin<&mut Window>, width: f64, height: f64);
        fn window_set_content(window: Pin<&mut Window>, content: UniquePtr<View>);
        fn window_show(window: Pin<&mut Window>);
        fn window_on_close_requested(window: Pin<&mut Window>, callback: Box<Callback>);

        fn column_new() -> UniquePtr<View>;
        fn row_new() -> UniquePtr<View>;
        fn label_new(text: &str) -> UniquePtr<View>;
        fn button_new(text: &str, on_clicked: Box<Callback>) -> UniquePtr<View>;
        fn view_add_child(parent: Pin<&mut View>, child: UniquePtr<View>);
        fn view_set_enabled(view: Pin<&mut View>, enabled: bool);
        fn view_set_visible(view: Pin<&mut View>, visible: bool);
        fn view_set_fill(view: Pin<&mut View>, fill_width: bool, fill_height: bool);
        fn view_set_preferred_size(view: Pin<&mut View>, width: f64, height: f64);
        fn box_set_spacing(view: Pin<&mut View>, spacing: f64);
        fn box_set_margins(view: Pin<&mut View>, left: f64, top: f64, right: f64, bottom: f64);
        fn label_set_text(view: Pin<&mut View>, text: &str);
        fn label_set_font_size(view: Pin<&mut View>, size: f64);
        fn label_set_weight(view: Pin<&mut View>, weight: i32);
        fn button_set_text(view: Pin<&mut View>, text: &str);
        fn button_set_on_clicked(view: Pin<&mut View>, on_clicked: Box<Callback>);

        fn menu_new() -> UniquePtr<Menu>;
        fn menu_add_item(
            menu: Pin<&mut Menu>,
            text: &str,
            action: Box<Callback>,
            shortcut: &str,
        ) -> usize;
        fn menu_add_separator(menu: Pin<&mut Menu>);
        /// The submenu belongs to `menu`.
        unsafe fn menu_add_submenu(menu: Pin<&mut Menu>, text: &str) -> *mut Menu;
        fn menu_set_item_enabled(menu: Pin<&mut Menu>, index: usize, enabled: bool);
        fn menu_set_item_checked(menu: Pin<&mut Menu>, index: usize, checked: bool);
        fn menu_set_item_key(menu: Pin<&mut Menu>, index: usize, key: &str, modifiers: u32);
        fn menu_set_role(menu: Pin<&mut Menu>, role: i32);
    }
}

/// A Rust closure the toolkit calls back.
pub struct Callback(Box<dyn FnMut()>);

fn call_callback(callback: &mut Callback) {
    // Unwinding into C++ is undefined behaviour, so a panicking callback ends the process.
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (callback.0)())).is_err() {
        eprintln!("cutefish-toolkit: a callback panicked; aborting");
        std::process::abort();
    }
}

pub(crate) fn callback(f: impl FnMut() + 'static) -> Box<Callback> {
    Box::new(Callback(Box::new(f)))
}

// ---------------------------------------------------------------------------------------------
// Application
// ---------------------------------------------------------------------------------------------

static APP_EXISTS: AtomicBool = AtomicBool::new(false);

struct AppInner {
    // Declaration order is drop order: the application goes before the menu it shows.
    #[allow(dead_code)] // owns the C++ object; used through `app_ptr`
    app: UniquePtr<ffi::Application>,
    app_ptr: NonNull<ffi::Application>,
    main_menu: RefCell<Option<Menu>>,
    dock_menu: RefCell<Option<Menu>>,
}

impl AppInner {
    fn app(&self) -> Pin<&mut ffi::Application> {
        // SAFETY: the pointer comes from the UniquePtr this struct owns, and everything runs on
        // one thread; the reference only lives for the single call it is passed to.
        unsafe { Pin::new_unchecked(&mut *self.app_ptr.as_ptr()) }
    }
}

impl Drop for AppInner {
    fn drop(&mut self) {
        APP_EXISTS.store(false, Ordering::SeqCst);
    }
}

/// The process-wide toolkit state: the event loop and the compositor connection. Make one,
/// before any window. Like the C++ `Application`, it **exits the process if the compositor
/// cannot be reached**.
#[derive(Clone)]
pub struct App {
    inner: Rc<AppInner>,
}

impl App {
    /// `None` if an application already exists in this process.
    pub fn new() -> Option<App> {
        if APP_EXISTS.swap(true, Ordering::SeqCst) {
            return None;
        }
        let args: Vec<String> = std::env::args().collect();
        let app = ffi::app_new(args);
        let app_ptr = NonNull::new(app.as_mut_ptr()).expect("Application::new returned null");
        Some(App { inner: Rc::new(AppInner { app, app_ptr, main_menu: RefCell::new(None), dock_menu: RefCell::new(None) }) })
    }

    /// Names the desktop entry every window carries. Defaults to the executable's name.
    pub fn set_application_id(&self, id: &str) {
        ffi::app_set_application_id(self.inner.app(), id);
    }

    /// The menu the global menu bar shows while one of the application's windows is active.
    /// The top-level rows are the bar's entries.
    pub fn set_main_menu(&self, mut menu: Menu) {
        let menu_ptr = menu.ptr();
        // SAFETY: the menu is kept alive in `main_menu` for as long as the application is.
        ffi::app_set_main_menu(self.inner.app(), unsafe { Pin::new_unchecked(&mut *menu_ptr.as_ptr()) });
        *self.inner.main_menu.borrow_mut() = Some(menu);
    }

    /// Runs the event loop until [`quit`] or the last window closes; returns the exit code.
    pub fn run(&self) -> i32 {
        ffi::app_run(self.inner.app())
    }
}

/// Asks the event loop to stop with `code`. Does nothing without an [`App`].
pub fn quit(code: i32) {
    ffi::app_quit(code);
}

// ---------------------------------------------------------------------------------------------
// Views
// ---------------------------------------------------------------------------------------------

/// Liveness of a tree of views. A tree adopted by another (a scroll view's content, a window's
/// root) is linked to the new owner, so its handles die with it.
pub(crate) struct AliveNode {
    dead: Cell<bool>,
    parent: RefCell<Option<Alive>>,
}

pub(crate) type Alive = Rc<AliveNode>;

impl AliveNode {
    pub(crate) fn new() -> Alive {
        Rc::new(AliveNode { dead: Cell::new(false), parent: RefCell::new(None) })
    }

    pub(crate) fn is_alive(&self) -> bool {
        !self.dead.get() && self.parent.borrow().as_ref().map_or(true, |p| p.is_alive())
    }

    /// The views of this tree are being destroyed.
    pub(crate) fn kill(&self) {
        self.dead.set(true);
    }

    /// The tree no longer belongs to anything (it was taken out of its parent).
    pub(crate) fn unlink(&self) {
        *self.parent.borrow_mut() = None;
    }

    /// From now on this tree is only alive while `owner` is.
    pub(crate) fn link_to(&self, owner: &Alive) {
        *self.parent.borrow_mut() = Some(owner.clone());
    }
}

thread_local! {
    // The tree currently in each replaceable slot of a view (a scroll view's content, ...).
    static SLOTS: RefCell<std::collections::HashMap<(usize, &'static str), Alive>> =
        RefCell::new(std::collections::HashMap::new());
}

thread_local! {
    // One liveness node per view the safe layer knows, so that two handles to the same view
    // always die together.
    static VIEWS: RefCell<std::collections::HashMap<usize, std::rc::Weak<AliveNode>>> =
        RefCell::new(std::collections::HashMap::new());
}

/// The liveness node of the view at `ptr`: the existing live one, or a new one whose life is tied
/// to `parent`'s (a view is only alive while the tree above it is).
pub(crate) fn node_for(ptr: *const ffi::View, parent: Option<&Alive>) -> Alive {
    let addr = ptr as usize;
    VIEWS.with(|views| {
        let mut views = views.borrow_mut();
        if let Some(node) = views.get(&addr).and_then(|w| w.upgrade()) {
            if node.is_alive() {
                return node;
            }
        }
        if views.len() > 4096 {
            views.retain(|_, w| w.upgrade().is_some_and(|n| n.is_alive()));
        }
        let node = AliveNode::new();
        if let Some(parent) = parent {
            node.link_to(parent);
        }
        views.insert(addr, Rc::downgrade(&node));
        node
    })
}

/// A handle to a view the toolkit made on its own (a row of a list, a combo box's field), in
/// the tree of `owner`. `None` for a null pointer.
pub(crate) fn handle_for<K>(ptr: *mut ffi::View, owner: &Alive) -> Option<Handle<K>> {
    let ptr = NonNull::new(ptr)?;
    Some(Handle { ptr, alive: node_for(ptr.as_ptr(), Some(owner)), _kind: PhantomData })
}

/// The view in a named slot is being destroyed by the toolkit: its handles go dead.
pub(crate) fn kill_slot<K>(owner: &Handle<K>, slot: &'static str) {
    let key = (owner.ptr.as_ptr() as usize, slot);
    SLOTS.with(|slots| {
        if let Some(old) = slots.borrow_mut().remove(&key) {
            old.kill();
        }
    });
}

/// For a view that holds one replaceable child in a named slot: call before handing the new
/// child over. The child that was there is being destroyed, so its handles go dead; `new` is
/// remembered as the slot's tree.
#[allow(dead_code)]
pub(crate) fn replace_slot<K>(owner: &Handle<K>, slot: &'static str, new: &Alive) {
    let key = (owner.ptr.as_ptr() as usize, slot);
    SLOTS.with(|slots| {
        if let Some(old) = slots.borrow_mut().insert(key, new.clone()) {
            if !Rc::ptr_eq(&old, new) {
                old.kill();
            }
        }
    });
}

/// Marker types for [`Handle`].
pub struct Column;
pub struct Row;
pub struct Label;
pub struct Button;

/// A view that lays out children.
pub trait Container {}
impl Container for Column {}
impl Container for Row {}

/// A reference to a view in a tree. Cheap to clone; does nothing once the view is gone.
pub struct Handle<K> {
    ptr: NonNull<ffi::View>,
    alive: Alive,
    _kind: PhantomData<K>,
}

impl<K> Clone for Handle<K> {
    fn clone(&self) -> Self {
        Handle { ptr: self.ptr, alive: self.alive.clone(), _kind: PhantomData }
    }
}

impl<K> Handle<K> {
    pub(crate) fn with<R>(&self, f: impl FnOnce(Pin<&mut ffi::View>) -> R) -> Option<R> {
        if !self.alive.is_alive() {
            return None;
        }
        // SAFETY: `alive` is cleared before the view is destroyed, and the reference lives only
        // for the one call `f` makes into the toolkit, on the single UI thread.
        Some(f(unsafe { Pin::new_unchecked(&mut *self.ptr.as_ptr()) }))
    }

    /// `false` once the window or tree holding the view has been destroyed.
    pub fn is_alive(&self) -> bool {
        self.alive.is_alive()
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.with(|v| ffi::view_set_enabled(v, enabled));
    }

    pub fn set_visible(&self, visible: bool) {
        self.with(|v| ffi::view_set_visible(v, visible));
    }

    /// Whether the view takes the space left over in its parent layout.
    pub fn fill(&self, width: bool, height: bool) {
        self.with(|v| ffi::view_set_fill(v, width, height));
    }

    /// Logical pixels; pass a negative value to leave one at the view's own size hint.
    pub fn preferred_size(&self, width: f64, height: f64) {
        self.with(|v| ffi::view_set_preferred_size(v, width, height));
    }

    pub(crate) fn child<C>(&self, view: UniquePtr<ffi::View>) -> Handle<C> {
        let ptr = NonNull::new(view.as_mut_ptr()).expect("toolkit returned a null view");
        // The parent owns the view from here on. If the parent is already gone the view is
        // simply dropped, and the handle is dead with it.
        self.with(|parent| ffi::view_add_child(parent, view));
        Handle { ptr, alive: node_for(ptr.as_ptr(), Some(&self.alive)), _kind: PhantomData }
    }
}

impl<K: Container> Handle<K> {
    /// Adds a tree built apart (or taken out of another parent) as the last child. The tree's
    /// handles live as long as this view does.
    pub fn add<C>(&self, root: Root<C>) -> Handle<C> {
        let handle = root.handle.clone();
        let view = root.adopt(&self.alive);
        self.with(|parent| ffi::view_add_child(parent, view));
        handle
    }

    pub fn column(&self) -> Handle<Column> {
        self.child(ffi::column_new())
    }

    pub fn row(&self) -> Handle<Row> {
        self.child(ffi::row_new())
    }

    pub fn label(&self, text: &str) -> Handle<Label> {
        self.child(ffi::label_new(text))
    }

    pub fn button(&self, text: &str, on_click: impl FnMut() + 'static) -> Handle<Button> {
        self.child(ffi::button_new(text, callback(on_click)))
    }

    pub fn spacing(&self, spacing: f64) {
        self.with(|v| ffi::box_set_spacing(v, spacing));
    }

    pub fn margins(&self, left: f64, top: f64, right: f64, bottom: f64) {
        self.with(|v| ffi::box_set_margins(v, left, top, right, bottom));
    }
}

impl Handle<Label> {
    pub fn set_text(&self, text: &str) {
        self.with(|v| ffi::label_set_text(v, text));
    }

    pub fn set_font_size(&self, size: f64) {
        self.with(|v| ffi::label_set_font_size(v, size));
    }

    /// CSS-style weight, 400 normal, 600 semibold, 700 bold.
    pub fn set_weight(&self, weight: i32) {
        self.with(|v| ffi::label_set_weight(v, weight));
    }
}

impl Handle<Button> {
    pub fn set_text(&self, text: &str) {
        self.with(|v| ffi::button_set_text(v, text));
    }

    pub fn on_click(&self, f: impl FnMut() + 'static) {
        self.with(|v| ffi::button_set_on_clicked(v, callback(f)));
    }
}

/// A tree that is not in a window yet, and owns its views until it is. A `Root<Column>` or
/// `Root<Row>` derefs to the [`Handle`] with all the methods for adding views.
pub struct Root<K> {
    handle: Handle<K>,
    owned: Option<UniquePtr<ffi::View>>,
}

impl Root<Column> {
    pub fn new() -> Self {
        Self::from_view(ffi::column_new())
    }
}

impl Root<Row> {
    pub fn new() -> Self {
        Self::from_view(ffi::row_new())
    }
}

impl<K> Root<K> {
    pub(crate) fn from_view(view: UniquePtr<ffi::View>) -> Self {
        let ptr = NonNull::new(view.as_mut_ptr()).expect("toolkit returned a null view");
        Root {
            handle: {
                let alive = node_for(ptr.as_ptr(), None);
                // A view taken out of a parent is no longer tied to it.
                alive.unlink();
                Handle { ptr, alive, _kind: PhantomData }
            },
            owned: Some(view),
        }
    }
}

impl<K> Root<K> {
    /// For a view that takes a whole tree as a child (or a window as its content): hands over the
    /// toolkit view, and ties the tree's handles to `owner`. Returns the view for the C++ call.
    pub(crate) fn adopt(mut self, owner: &Alive) -> UniquePtr<ffi::View> {
        self.handle.alive.link_to(owner);
        self.owned.take().expect("a Root always owns its view until it is adopted")
    }

    pub(crate) fn alive(&self) -> &Alive {
        &self.handle.alive
    }
}

impl<K> Deref for Root<K> {
    type Target = Handle<K>;
    fn deref(&self) -> &Handle<K> {
        &self.handle
    }
}

impl<K> Drop for Root<K> {
    fn drop(&mut self) {
        // Still owned here means it was never given to a window: its views die with it.
        if self.owned.is_some() {
            self.handle.alive.kill();
        }
    }
}

// `Column::new()` / `Row::new()` read better than `Root::<Column>::new()`.
impl Column {
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Root<Column> {
        Root::<Column>::new()
    }
}

impl Row {
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Root<Row> {
        Root::<Row>::new()
    }
}

// ---------------------------------------------------------------------------------------------
// Window
// ---------------------------------------------------------------------------------------------

/// A toplevel window. Its content is the tree you give it; closing it quits the application
/// unless [`on_close_requested`](Window::on_close_requested) is set.
pub struct Window {
    // Dropped first: windows must go before the application.
    #[allow(dead_code)] // owns the C++ object; used through `win_ptr`
    win: UniquePtr<ffi::Window>,
    win_ptr: NonNull<ffi::Window>,
    // The window's own menu; after `win`, so the window goes first.
    main_menu: Option<Menu>,
    alive: Alive,
    content_alive: Option<Alive>,
    _app: Rc<AppInner>,
}

impl Window {
    pub fn new(app: &App) -> Window {
        let win = ffi::window_new();
        let win_ptr = NonNull::new(win.as_mut_ptr()).expect("toolkit returned a null window");
        Window { win, win_ptr, main_menu: None, alive: AliveNode::new(), content_alive: None, _app: app.inner.clone() }
    }

    pub(crate) fn win(&mut self) -> Pin<&mut ffi::Window> {
        // SAFETY: owned by `self.win`; used for one call at a time.
        unsafe { Pin::new_unchecked(&mut *self.win_ptr.as_ptr()) }
    }

    pub fn set_title(&mut self, title: &str) {
        ffi::window_set_title(self.win(), title);
    }

    /// The size the window asks for, in logical pixels.
    pub fn resize(&mut self, width: f64, height: f64) {
        ffi::window_resize(self.win(), width, height);
    }

    pub fn set_minimum_size(&mut self, width: f64, height: f64) {
        ffi::window_set_minimum_size(self.win(), width, height);
    }

    /// Gives the window the tree. A previous content is destroyed, and its handles go dead.
    pub fn set_content<K>(&mut self, root: Root<K>) {
        if let Some(old) = self.content_alive.replace(root.alive().clone()) {
            old.kill();
        }
        let view = root.adopt(&self.alive);
        ffi::window_set_content(self.win(), view);
    }

    #[allow(dead_code)]
    pub(crate) fn alive(&self) -> &Alive {
        &self.alive
    }

    pub fn show(&mut self) {
        ffi::window_show(self.win());
    }

    /// Called when the user closes the window; the application then no longer quits by itself.
    pub fn on_close_requested(&mut self, f: impl FnMut() + 'static) {
        ffi::window_on_close_requested(self.win(), callback(f));
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        self.alive.kill();
    }
}

// ---------------------------------------------------------------------------------------------
// Menus
// ---------------------------------------------------------------------------------------------

/// Key modifier flags for [`MenuItem::key`].
pub mod modifiers {
    pub const NONE: u32 = 0;
    pub const SHIFT: u32 = 1 << 0;
    pub const CONTROL: u32 = 1 << 1;
    pub const ALT: u32 = 1 << 2;
    pub const SUPER: u32 = 1 << 3;
}

/// What a submenu of the main menu is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuRole {
    None = 0,
    /// The application's own menu, opened from its name in the bar.
    Application = 1,
    Windows = 2,
    Help = 3,
    Services = 4,
}

/// A menu, usually the application's main menu: see [`App::set_main_menu`].
pub struct Menu {
    menu: UniquePtr<ffi::Menu>,
}

impl Menu {
    /// Builds a menu: the top-level rows of a main menu are its submenus.
    pub fn build(f: impl FnOnce(&mut MenuBuilder<'_>)) -> Menu {
        let mut menu = Menu { menu: ffi::menu_new() };
        let mut builder = MenuBuilder { ptr: menu.ptr(), _menu: PhantomData };
        f(&mut builder);
        menu
    }

    fn ptr(&mut self) -> NonNull<ffi::Menu> {
        NonNull::new(self.menu.as_mut_ptr()).expect("toolkit returned a null menu")
    }
}

/// Adds rows to a menu or one of its submenus.
pub struct MenuBuilder<'a> {
    ptr: NonNull<ffi::Menu>,
    _menu: PhantomData<&'a mut ffi::Menu>,
}

impl<'a> MenuBuilder<'a> {
    fn menu(&mut self) -> Pin<&mut ffi::Menu> {
        // SAFETY: the menu is owned by the root `Menu` that `Menu::build` is constructing, or by
        // an ancestor of this submenu; the borrow lasts one call.
        unsafe { Pin::new_unchecked(&mut *self.ptr.as_ptr()) }
    }

    /// A row that calls `action` when chosen. Style it with the returned [`MenuItem`].
    pub fn item(&mut self, text: &str, action: impl FnMut() + 'static) -> MenuItem<'_> {
        let index = ffi::menu_add_item(self.menu(), text, callback(action), "");
        MenuItem { ptr: self.ptr, index, _builder: PhantomData }
    }

    pub fn separator(&mut self) {
        ffi::menu_add_separator(self.menu());
    }

    /// A row that opens a submenu, which `build` fills.
    pub fn submenu(&mut self, text: &str, build: impl FnOnce(&mut MenuBuilder<'_>)) {
        // SAFETY: the submenu belongs to this menu and is alive as long as it is.
        let sub = unsafe { ffi::menu_add_submenu(self.menu(), text) };
        let Some(ptr) = NonNull::new(sub) else { return };
        build(&mut MenuBuilder { ptr, _menu: PhantomData });
    }

    /// What this submenu is for in the main menu.
    pub fn role(&mut self, role: MenuRole) {
        ffi::menu_set_role(self.menu(), role as i32);
    }
}

/// A row just added to a menu.
pub struct MenuItem<'b> {
    ptr: NonNull<ffi::Menu>,
    index: usize,
    _builder: PhantomData<&'b mut ()>,
}

impl<'b> MenuItem<'b> {
    fn menu(&self) -> Pin<&mut ffi::Menu> {
        // SAFETY: as for `MenuBuilder::menu`; the item borrows the builder that owns the menu.
        unsafe { Pin::new_unchecked(&mut *self.ptr.as_ptr()) }
    }

    /// The key that chooses the row, a character or a key name such as `"Return"` or `"F5"`,
    /// with [`modifiers`]. The desktop only *shows* it; your app handles the key itself.
    pub fn key(self, key: &str, modifiers: u32) -> Self {
        ffi::menu_set_item_key(self.menu(), self.index, key, modifiers);
        self
    }

    pub fn enabled(self, enabled: bool) -> Self {
        ffi::menu_set_item_enabled(self.menu(), self.index, enabled);
        self
    }

    /// Shows a check mark in front of the row.
    pub fn checked(self, checked: bool) -> Self {
        ffi::menu_set_item_checked(self.menu(), self.index, checked);
        self
    }
}
