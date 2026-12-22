#include "cutefish-toolkit/src/lib.rs.h"

#include <functional>
#include <string>
#include <vector>

#include "ui/button.h"
#include "ui/label.h"
#include "ui/layout.h"

namespace cutefish_rs {

namespace ui = cutefish::ui;

namespace {

std::string str(rust::Str s) { return std::string(s.data(), s.size()); }

// std::function must be copyable, a rust::Box is not.
std::function<void()> wrap(rust::Box<Callback> callback)
{
    auto shared = std::make_shared<rust::Box<Callback>>(std::move(callback));
    return [shared] { call_callback(**shared); };
}

template<typename T>
T* as(View& view)
{
    return dynamic_cast<T*>(&view);
}

} // namespace

// ---- Application ----

std::unique_ptr<Application> app_new(rust::Vec<rust::String> args)
{
    std::vector<std::string> storage;
    for (const auto& arg : args)
        storage.emplace_back(arg);
    if (storage.empty())
        storage.emplace_back("app");
    std::vector<char*> argv;
    for (auto& arg : storage)
        argv.push_back(arg.data());
    argv.push_back(nullptr);
    return std::make_unique<Application>(static_cast<int>(storage.size()), argv.data());
}

int32_t app_run(Application& app) { return app.run(); }

void app_quit(int32_t code)
{
    if (auto* app = Application::instance())
        app->quit(code);
}

void app_set_application_id(Application& app, rust::Str id) { app.setApplicationId(str(id)); }

void app_set_main_menu(Application& app, Menu& menu) { app.setMainMenu(&menu); }

// ---- Window ----

std::unique_ptr<Window> window_new() { return std::make_unique<Window>(); }

void window_set_title(Window& window, rust::Str title) { window.setTitle(str(title)); }

void window_resize(Window& window, double width, double height) { window.resize({width, height}); }

void window_set_minimum_size(Window& window, double width, double height)
{
    window.setMinimumSize({width, height});
}

void window_set_content(Window& window, std::unique_ptr<View> content)
{
    window.setContentView(std::move(content));
}

void window_show(Window& window) { window.show(); }

void window_on_close_requested(Window& window, rust::Box<Callback> callback)
{
    window.onCloseRequested = wrap(std::move(callback));
}

// ---- Views ----

std::unique_ptr<View> column_new() { return std::make_unique<ui::Column>(); }

std::unique_ptr<View> row_new() { return std::make_unique<ui::Row>(); }

std::unique_ptr<View> label_new(rust::Str text) { return std::make_unique<ui::Label>(str(text)); }

std::unique_ptr<View> button_new(rust::Str text, rust::Box<Callback> on_clicked)
{
    auto button = std::make_unique<ui::Button>(str(text));
    button->onClicked = wrap(std::move(on_clicked));
    return button;
}

void view_add_child(View& parent, std::unique_ptr<View> child) { parent.addChild(std::move(child)); }

void view_set_enabled(View& view, bool enabled) { view.setEnabled(enabled); }

void view_set_visible(View& view, bool visible) { view.setVisible(visible); }

void view_set_fill(View& view, bool fill_width, bool fill_height)
{
    ui::LayoutHints hints = view.layoutHints();
    hints.fillWidth = fill_width;
    hints.fillHeight = fill_height;
    view.setLayoutHints(hints);
}

void view_set_preferred_size(View& view, double width, double height)
{
    ui::LayoutHints hints = view.layoutHints();
    hints.preferredWidth = width;
    hints.preferredHeight = height;
    view.setLayoutHints(hints);
}

void box_set_spacing(View& view, double spacing)
{
    if (auto* box = as<ui::BoxLayout>(view))
        box->setSpacing(spacing);
}

void box_set_margins(View& view, double left, double top, double right, double bottom)
{
    if (auto* box = as<ui::BoxLayout>(view))
        box->setMargins({left, top, right, bottom});
}

void label_set_text(View& view, rust::Str text)
{
    if (auto* label = as<ui::Label>(view))
        label->setText(str(text));
}

void label_set_font_size(View& view, double size)
{
    if (auto* label = as<ui::Label>(view))
        label->setFontSize(size);
}

void label_set_weight(View& view, int32_t weight)
{
    if (auto* label = as<ui::Label>(view))
        label->setWeight(weight);
}

void button_set_text(View& view, rust::Str text)
{
    if (auto* button = as<ui::Button>(view))
        button->setText(str(text));
}

void button_set_on_clicked(View& view, rust::Box<Callback> on_clicked)
{
    if (auto* button = as<ui::Button>(view))
        button->onClicked = wrap(std::move(on_clicked));
}

// ---- Menu ----

std::unique_ptr<Menu> menu_new() { return std::make_unique<Menu>(); }

size_t menu_add_item(Menu& menu, rust::Str text, rust::Box<Callback> action, rust::Str shortcut)
{
    return menu.addItem(str(text), wrap(std::move(action)), str(shortcut));
}

void menu_add_separator(Menu& menu) { menu.addSeparator(); }

Menu* menu_add_submenu(Menu& menu, rust::Str text) { return menu.addSubmenu(str(text)); }

void menu_set_item_enabled(Menu& menu, size_t index, bool enabled) { menu.setItemEnabled(index, enabled); }

void menu_set_item_checked(Menu& menu, size_t index, bool checked) { menu.setItemChecked(index, checked); }

void menu_set_item_key(Menu& menu, size_t index, rust::Str key, uint32_t modifiers)
{
    menu.setItemKeyEquivalent(index, str(key), modifiers);
}

void menu_set_role(Menu& menu, int32_t role) { menu.setRole(static_cast<ui::MenuRole>(role)); }

} // namespace cutefish_rs
