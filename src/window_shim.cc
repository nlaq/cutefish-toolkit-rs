#include "cutefish-toolkit/src/window.rs.h"

#include <functional>
#include <map>
#include <memory>
#include <optional>
#include <string>

namespace cutefish_rs_window {

namespace ui = cutefish::ui;

namespace {

std::string str(rust::Str s) { return std::string(s.data(), s.size()); }

rust::Vec<double> nums(std::initializer_list<double> values)
{
    rust::Vec<double> out;
    for (double v : values)
        out.push_back(v);
    return out;
}

template<typename Cb, typename Call, typename... Args>
auto wrap(rust::Box<Cb> box, Call call)
{
    auto shared = std::make_shared<rust::Box<Cb>>(std::move(box));
    return [shared, call](Args... args) { return call(**shared, args...); };
}

std::function<void()> unit(rust::Box<UnitCb> cb)
{
    return wrap<UnitCb, void (*)(UnitCb&)>(std::move(cb), call_unit);
}

std::function<void(const std::string&)> text(rust::Box<StrCb> cb)
{
    return wrap<StrCb, void (*)(StrCb&, const std::string&), const std::string&>(
        std::move(cb), [](StrCb& c, const std::string& s) { call_str(c, rust::Str(s)); });
}

ui::PopupAnchor anchor(int32_t v) { return static_cast<ui::PopupAnchor>(v); }

// One subscription per signal: setting a handler again replaces the old one.
cutefish::base::Subscription g_screens;
cutefish::base::Subscription g_language;

} // namespace

// ---- Window ----

void window_set_maximum_size(Window& w, double width, double height) { w.setMaximumSize(ui::SizeF{width, height}); }
void window_set_fits_content_height(Window& w, bool v) { w.setFitsContentHeight(v); }
void window_set_hinted_text_layout(Window& w, bool v) { w.setHintedTextLayout(v); }
bool window_hinted_text_layout(const Window& w) { return w.hintedTextLayout(); }
void window_set_resize_around_center(Window& w, bool v) { w.setResizeAroundCenter(v); }
void window_set_restore_id(Window& w, rust::Str id) { w.setRestoreId(str(id)); }
void window_set_placement_anchor(Window& w, bool has, double x, double y, double width, double height, int32_t a,
                                 int32_t g)
{
    if (!has) {
        w.setPlacementAnchor(std::nullopt);
        return;
    }
    ui::PlacementAnchor p;
    p.rect = ui::RectF{x, y, width, height};
    p.anchor = anchor(a);
    p.gravity = anchor(g);
    w.setPlacementAnchor(p);
}
void window_set_casts_shadow(Window& w, bool v) { w.setCastsShadow(v); }
void window_set_opacity(Window& w, double v) { w.setOpacity(v); }
void window_set_input_transparent(Window& w, bool v) { w.setInputTransparent(v); }
void window_set_full_screen_bars(Window& w, int32_t height, bool push) { w.setFullScreenBars(height, push); }
void window_set_full_screen_reveal_handler(Window& w, rust::Box<IntIntCb> cb)
{
    w.setFullScreenRevealHandler(wrap<IntIntCb, void (*)(IntIntCb&, int, int), int, int>(
        std::move(cb), [](IntIntCb& c, int a, int b) { call_int_int(c, a, b); }));
}
void window_hold_presentation(Window& w) { w.holdPresentation(); }
void window_release_presentation(Window& w) { w.releasePresentation(); }
bool window_set_screen_position(Window& w, double x, double y) { return w.setScreenPosition(ui::PointF{x, y}); }
rust::Vec<double> window_screen_position(const Window& w)
{
    if (!w.screenPosition())
        return rust::Vec<double>();
    return nums({w.screenPosition()->x, w.screenPosition()->y});
}
void window_on_screen_position_changed(Window& w, rust::Box<UnitCb> cb) { w.onScreenPositionChanged = unit(std::move(cb)); }
void window_set_user_resizable(Window& w, bool v) { w.setUserResizable(v); }
void window_set_skip_taskbar(Window& w, bool v) { w.setSkipTaskbar(v); }
void window_set_always_on_top(Window& w, bool v) { w.setAlwaysOnTop(v); }
void window_set_level(Window& w, int32_t level) { w.setLevel(static_cast<ui::WindowLevel>(level)); }
void window_set_header_dark_mode(Window& w, int32_t mode)
{
    if (mode < 0)
        w.setHeaderDarkMode(std::nullopt);
    else
        w.setHeaderDarkMode(mode != 0);
}
int32_t window_header_dark_mode(const Window& w) { return w.headerDarkMode() ? 1 : 0; }
void window_hide(Window& w) { w.hide(); }
bool window_is_hidden(const Window& w) { return w.isHidden(); }
void window_start_move(Window& w) { w.startMove(); }
void window_set_maximized(Window& w, bool v) { w.setMaximized(v); }
void window_set_full_screen(Window& w, bool v) { w.setFullScreen(v); }
void window_minimize(Window& w) { w.minimize(); }
void window_hide_application(Window& w) { w.hideApplication(); }
void window_set_transient_parent(Window& w, Window& parent, bool modal)
{
    if (&w != &parent)
        w.setTransientParent(&parent, modal);
}
void window_clear_transient_parent(Window& w) { w.setTransientParent(nullptr, false); }
void window_set_transient_for_foreign(Window& w, rust::Str handle, bool modal) { w.setTransientForForeign(str(handle), modal); }
bool window_set_desktop_role(Window& w, rust::Str output) { return w.setDesktopRole(str(output)); }
void window_set_desktop_output(Window& w, rust::Str output) { w.setDesktopOutput(str(output)); }
void window_activate_desktop(Window& w) { w.activateDesktop(); }
rust::Vec<double> window_work_area(const Window& w)
{
    const auto& r = w.workArea();
    return nums({r.x, r.y, r.width, r.height});
}
void window_on_work_area_changed(Window& w, rust::Box<UnitCb> cb) { w.onWorkAreaChanged = unit(std::move(cb)); }
rust::Vec<double> window_available_size(const Window& w)
{
    auto s = w.availableSize();
    return nums({s.width, s.height});
}
void window_set_restores_size(Window& w, rust::Str id) { w.setRestoresSize(str(id)); }
uint32_t window_states(const Window& w)
{
    const auto& s = w.states();
    return (s.activated ? 1u : 0u) | (s.maximized ? 2u : 0u) | (s.fullScreen ? 4u : 0u) | (s.tiled ? 8u : 0u);
}
bool window_is_interactively_resized(const Window& w) { return w.isInteractivelyResized(); }
double window_scale(const Window& w) { return w.scale(); }
bool window_has_keyboard_focus(const Window& w) { return w.hasKeyboardFocus(); }
rust::Vec<double> window_screen_size(const Window& w)
{
    auto s = w.screenSize();
    return nums({s.width, s.height});
}
rust::Vec<double> window_size(const Window& w)
{
    auto s = w.size();
    return nums({s.width, s.height});
}
bool window_is_active(const Window& w) { return w.isActive(); }
void window_activate(Window& w) { w.activate(); }
void window_activate_with_token(Window& w, rust::Str token) { w.activate(str(token)); }
void window_export_handle(Window& w, rust::Box<StrCb> cb) { w.exportHandle(text(std::move(cb))); }
void window_request_activation_token(Window& w, rust::Box<StrCb> cb) { w.requestActivationToken(text(std::move(cb))); }
void window_request_layout(Window& w) { w.requestLayout(); }
void window_request_paint(Window& w) { w.requestPaint(); }
View* window_focus_view(const Window& w) { return w.focusView(); }
View* window_overlay(Window& w) { return w.overlay(); }
int32_t window_add_shortcut(Window& w, uint32_t modifiers, uint32_t key, rust::Box<UnitCb> cb)
{
    return w.addShortcut(modifiers, key, unit(std::move(cb)));
}
void window_remove_shortcut(Window& w, int32_t id) { w.removeShortcut(id); }
rust::String window_layout_dump(const Window& w) { return rust::String(w.layoutDump()); }
rust::Vec<uint64_t> window_frame_statistics(const Window& w)
{
    const auto& s = w.frameStatistics();
    rust::Vec<uint64_t> out;
    for (uint64_t v : {s.firstSwapNs, s.firstPresentedNs, s.rendered, s.presented, s.discarded})
        out.push_back(v);
    return out;
}
void window_on_states_changed(Window& w, rust::Box<UnitCb> cb) { w.onStatesChanged = unit(std::move(cb)); }
void window_on_interactive_resize_changed(Window& w, rust::Box<UnitCb> cb)
{
    w.onInteractiveResizeChanged = unit(std::move(cb));
}
void window_on_active_changed(Window& w, rust::Box<UnitCb> cb) { w.onActiveChanged = unit(std::move(cb)); }
void window_on_pointer_pressed(Window& w, rust::Box<IntPointCb> cb)
{
    w.onPointerPressed = wrap<IntPointCb, void (*)(IntPointCb&, ui::PointF, ui::MouseButton), ui::PointF, ui::MouseButton>(
        std::move(cb), [](IntPointCb& c, ui::PointF p, ui::MouseButton b) { call_int_point(c, int(b), p.x, p.y); });
}
bool window_pointer_inside(const Window& w) { return w.pointerInside(); }
rust::Vec<double> window_pointer_position(const Window& w)
{
    auto p = w.pointerPosition();
    return nums({p.x, p.y});
}
uint64_t window_frame_time_ns(const Window& w) { return w.frameTimeNs(); }
uint64_t window_refresh_ns(const Window& w) { return w.refreshNs(); }

// ---- Application ----

void app_set_whole_scale_rendering(bool v) { Application::setWholeScaleRendering(v); }
bool app_whole_scale_rendering() { return Application::wholeScaleRendering(); }
void app_set_output_scale_composition(bool v) { Application::setOutputScaleComposition(v); }
bool app_output_scale_composition() { return Application::outputScaleComposition(); }
rust::Vec<rust::String> app_arguments(const Application& app)
{
    rust::Vec<rust::String> out;
    for (const auto& a : app.arguments())
        out.push_back(rust::String(a));
    return out;
}
rust::String app_application_id(const Application& app) { return rust::String(app.applicationId()); }
rust::String app_take_activation_token(Application& app) { return rust::String(app.takeActivationToken()); }
void app_set_activation_token(Application& app, rust::Str token) { app.setActivationToken(str(token)); }
bool app_is_connection_lost(const Application& app) { return app.isConnectionLost(); }
size_t app_window_count(const Application& app) { return app.windows().size(); }
bool app_can_send_keys(const Application& app) { return app.canSendKeys(); }
bool app_send_key(Application& app, uint32_t code, bool pressed) { return app.sendKey(code, pressed); }
rust::Vec<ScreenData> app_screens(const Application& app)
{
    rust::Vec<ScreenData> out;
    for (const auto& s : app.screens()) {
        ScreenData d;
        d.name = rust::String(s.name);
        d.x = s.geometry.x;
        d.y = s.geometry.y;
        d.width = s.geometry.width;
        d.height = s.geometry.height;
        d.work_x = s.workArea.x;
        d.work_y = s.workArea.y;
        d.work_width = s.workArea.width;
        d.work_height = s.workArea.height;
        d.scale = s.scale;
        d.primary = s.primary;
        out.push_back(std::move(d));
    }
    return out;
}
void app_on_screens_changed(Application& app, rust::Box<UnitCb> cb) { g_screens = app.screensChanged.connect(unit(std::move(cb))); }
void app_on_language_changed(Application& app, rust::Box<UnitCb> cb) { g_language = app.languageChanged.connect(unit(std::move(cb))); }
void app_set_language_environment(Application& app, rust::Vec<rust::String> names, rust::Vec<rust::String> values)
{
    std::map<std::string, std::string> vars;
    for (size_t i = 0; i < names.size() && i < values.size(); ++i)
        vars[std::string(names[i])] = std::string(values[i]);
    app.setLanguageEnvironment(vars);
}

void window_set_main_menu(Window& w, ui::Menu& menu) { w.setMainMenu(&menu); }
void app_set_dock_menu(Application& app, ui::Menu& menu) { app.setDockMenu(&menu); }

} // namespace cutefish_rs_window
