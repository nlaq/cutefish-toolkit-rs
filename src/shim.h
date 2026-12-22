// C++ side of the bridge: thin free functions over the toolkit, in terms cxx can express.
#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/application.h"
#include "ui/menu.h"
#include "ui/view.h"
#include "ui/window.h"

namespace cutefish_rs {

struct Callback; // a Rust closure, defined on the Rust side

using cutefish::ui::Application;
using cutefish::ui::Menu;
using cutefish::ui::View;
using cutefish::ui::Window;

// Application
std::unique_ptr<Application> app_new(rust::Vec<rust::String> args);
int32_t app_run(Application& app);
void app_quit(int32_t code);
void app_set_application_id(Application& app, rust::Str id);
void app_set_main_menu(Application& app, Menu& menu);

// Window
std::unique_ptr<Window> window_new();
void window_set_title(Window& window, rust::Str title);
void window_resize(Window& window, double width, double height);
void window_set_minimum_size(Window& window, double width, double height);
void window_set_content(Window& window, std::unique_ptr<View> content);
void window_show(Window& window);
void window_on_close_requested(Window& window, rust::Box<Callback> callback);

// Views. A view made here is owned by whoever holds the unique_ptr until it is
// given to a parent view or a window, which then own it.
std::unique_ptr<View> column_new();
std::unique_ptr<View> row_new();
std::unique_ptr<View> label_new(rust::Str text);
std::unique_ptr<View> button_new(rust::Str text, rust::Box<Callback> on_clicked);
void view_add_child(View& parent, std::unique_ptr<View> child);
void view_set_enabled(View& view, bool enabled);
void view_set_visible(View& view, bool visible);
void view_set_fill(View& view, bool fill_width, bool fill_height);
void view_set_preferred_size(View& view, double width, double height);

// No-ops when the view is not of the kind the function is for.
void box_set_spacing(View& view, double spacing);
void box_set_margins(View& view, double left, double top, double right, double bottom);
void label_set_text(View& view, rust::Str text);
void label_set_font_size(View& view, double size);
void label_set_weight(View& view, int32_t weight);
void button_set_text(View& view, rust::Str text);
void button_set_on_clicked(View& view, rust::Box<Callback> on_clicked);

// Menu (desktop menus, and the main menu the menu bar shows)
std::unique_ptr<Menu> menu_new();
size_t menu_add_item(Menu& menu, rust::Str text, rust::Box<Callback> action, rust::Str shortcut);
void menu_add_separator(Menu& menu);
Menu* menu_add_submenu(Menu& menu, rust::Str text);
void menu_set_item_enabled(Menu& menu, size_t index, bool enabled);
void menu_set_item_checked(Menu& menu, size_t index, bool checked);
void menu_set_item_key(Menu& menu, size_t index, rust::Str key, uint32_t modifiers);
void menu_set_role(Menu& menu, int32_t role);

} // namespace cutefish_rs
