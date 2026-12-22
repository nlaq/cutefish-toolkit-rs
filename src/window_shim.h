#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/application.h"
#include "ui/menu.h"
#include "ui/window.h"

namespace cutefish_rs_window {

using cutefish::ui::Application;
using cutefish::ui::View;
using cutefish::ui::Window;

struct UnitCb;
struct IntIntCb;
struct IntPointCb;
struct StrCb;
struct ScreenData;

// ---- Window ----
void window_set_maximum_size(Window&, double width, double height);
void window_set_fits_content_height(Window&, bool);
void window_set_hinted_text_layout(Window&, bool);
bool window_hinted_text_layout(const Window&);
void window_set_resize_around_center(Window&, bool);
void window_set_restore_id(Window&, rust::Str);
void window_set_placement_anchor(Window&, bool has, double x, double y, double w, double h, int32_t anchor,
                                 int32_t gravity);
void window_set_casts_shadow(Window&, bool);
void window_set_opacity(Window&, double);
void window_set_input_transparent(Window&, bool);
void window_set_full_screen_bars(Window&, int32_t height, bool push);
void window_set_full_screen_reveal_handler(Window&, rust::Box<IntIntCb>);
void window_hold_presentation(Window&);
void window_release_presentation(Window&);
bool window_set_screen_position(Window&, double x, double y);
rust::Vec<double> window_screen_position(const Window&);
void window_on_screen_position_changed(Window&, rust::Box<UnitCb>);
void window_set_user_resizable(Window&, bool);
void window_set_skip_taskbar(Window&, bool);
void window_set_always_on_top(Window&, bool);
void window_set_level(Window&, int32_t);
void window_set_header_dark_mode(Window&, int32_t mode);
int32_t window_header_dark_mode(const Window&);
void window_hide(Window&);
bool window_is_hidden(const Window&);
void window_start_move(Window&);
void window_set_maximized(Window&, bool);
void window_set_full_screen(Window&, bool);
void window_minimize(Window&);
void window_hide_application(Window&);
void window_set_transient_parent(Window&, Window& parent, bool modal);
void window_clear_transient_parent(Window&);
void window_set_transient_for_foreign(Window&, rust::Str handle, bool modal);
bool window_set_desktop_role(Window&, rust::Str output);
void window_set_desktop_output(Window&, rust::Str output);
void window_activate_desktop(Window&);
rust::Vec<double> window_work_area(const Window&);
void window_on_work_area_changed(Window&, rust::Box<UnitCb>);
rust::Vec<double> window_available_size(const Window&);
void window_set_restores_size(Window&, rust::Str id);
// activated 1, maximized 2, full screen 4, tiled 8.
uint32_t window_states(const Window&);
bool window_is_interactively_resized(const Window&);
double window_scale(const Window&);
bool window_has_keyboard_focus(const Window&);
rust::Vec<double> window_screen_size(const Window&);
rust::Vec<double> window_size(const Window&);
bool window_is_active(const Window&);
void window_activate(Window&);
void window_activate_with_token(Window&, rust::Str token);
void window_export_handle(Window&, rust::Box<StrCb>);
void window_request_activation_token(Window&, rust::Box<StrCb>);
void window_request_layout(Window&);
void window_request_paint(Window&);
View* window_focus_view(const Window&);
View* window_overlay(Window&);
int32_t window_add_shortcut(Window&, uint32_t modifiers, uint32_t key, rust::Box<UnitCb>);
void window_remove_shortcut(Window&, int32_t id);
rust::String window_layout_dump(const Window&);
rust::Vec<uint64_t> window_frame_statistics(const Window&);
void window_on_states_changed(Window&, rust::Box<UnitCb>);
void window_on_interactive_resize_changed(Window&, rust::Box<UnitCb>);
void window_on_active_changed(Window&, rust::Box<UnitCb>);
// button: 0 left, 1 right, 2 middle, 3 back, 4 forward.
void window_on_pointer_pressed(Window&, rust::Box<IntPointCb>);
bool window_pointer_inside(const Window&);
rust::Vec<double> window_pointer_position(const Window&);
uint64_t window_frame_time_ns(const Window&);
uint64_t window_refresh_ns(const Window&);

// ---- Application ----
void app_set_whole_scale_rendering(bool);
bool app_whole_scale_rendering();
void app_set_output_scale_composition(bool);
bool app_output_scale_composition();
rust::Vec<rust::String> app_arguments(const Application&);
rust::String app_application_id(const Application&);
rust::String app_take_activation_token(Application&);
void app_set_activation_token(Application&, rust::Str);
bool app_is_connection_lost(const Application&);
size_t app_window_count(const Application&);
bool app_can_send_keys(const Application&);
bool app_send_key(Application&, uint32_t evdev_code, bool pressed);
rust::Vec<ScreenData> app_screens(const Application&);
void app_on_screens_changed(Application&, rust::Box<UnitCb>);
void app_on_language_changed(Application&, rust::Box<UnitCb>);
void app_set_language_environment(Application&, rust::Vec<rust::String> names, rust::Vec<rust::String> values);

void window_set_main_menu(Window&, cutefish::ui::Menu&);
void app_set_dock_menu(Application&, cutefish::ui::Menu&);

} // namespace cutefish_rs_window
