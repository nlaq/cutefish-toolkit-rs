#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/bitmap.h"
#include "ui/clipboard.h"
#include "ui/drag.h"
#include "ui/drop_down_popup.h"
#include "ui/file_drop_area.h"
#include "ui/menu.h"
#include "ui/subsurface.h"
#include "ui/window.h"

namespace cutefish_rs_popups {

using cutefish::ui::DropDownPopup;
using cutefish::ui::Menu;
using cutefish::ui::Subsurface;
using cutefish::ui::View;
using cutefish::ui::Window;

struct UnitCb;
struct IntCb;
struct IntIntCb;
struct IntBoolCb;
struct StrCb;
struct UrlPred;
struct StrListCb;
struct DragDataCb;
struct DataCb;
struct MimeEntry;

// ---- Menu popups and items ----
void menu_popup(Menu&, Window& window, double x, double y);
void menu_popup_at(Menu&, Window& window, double x, double y);
void menu_popup_for(Menu&, View& view, double gap, bool has_rect, double x, double y, double w, double h,
                    bool from_keyboard);
void menu_close(Menu&);
bool menu_is_open(const Menu&);
void menu_clear(Menu&);
void menu_items_changed(Menu&);
void menu_set_item_text(Menu&, size_t index, rust::Str);
void menu_set_item_visible(Menu&, size_t index, bool);
void menu_set_item_state(Menu&, size_t index, int32_t state);
void menu_set_item_shortcut(Menu&, size_t index, rust::Str);
void menu_set_item_icon(Menu&, size_t index, rust::Str);
void menu_set_item_glyph(Menu&, size_t index, rust::Str);
void menu_set_item_font_family(Menu&, size_t index, rust::Str);
void menu_set_item_maximum_width(Menu&, size_t index, double);
void menu_set_minimum_width(Menu&, double);
void menu_set_drop_down(Menu&, bool);
// edge: 0 none, 1 top, 2 bottom, 3 left, 4 right.
void menu_set_arrow(Menu&, int32_t edge, double x, double y);
void menu_set_arrow_size(Menu&, double width, double length);
void menu_set_continuous_corners(Menu&, bool);
void menu_set_available_geometry(Menu&, bool has, double x, double y, double w, double h);
rust::Vec<double> menu_implicit_size(Menu&, Window&);
double menu_minimum_edge_length(const Menu&);
void menu_on_closed(Menu&, rust::Box<UnitCb>);
void menu_on_about_to_show(Menu&, rust::Box<UnitCb>);
void menu_on_navigate_left(Menu&, rust::Box<UnitCb>);
void menu_on_navigate_right(Menu&, rust::Box<UnitCb>);

// ---- popup windows ----
// Placement: anchor rect x, y, w, h; anchor; gravity; offset x, y; flip x, flip y, slide, resize.
std::unique_ptr<Window> popup_window_new(Window& parent, rust::Slice<const double> placement, bool grab);
void window_set_popup_placement(Window&, rust::Slice<const double> placement);
bool window_is_popup(const Window&);

// ---- DropDownPopup ----
std::unique_ptr<DropDownPopup> make_drop_down_popup();
void drop_down_set_content(DropDownPopup&, std::unique_ptr<View> content);
View* drop_down_content(DropDownPopup&);
void drop_down_popup_for(DropDownPopup&, View& view, double gap, bool has_rect, double x, double y, double w, double h);
void drop_down_close(DropDownPopup&);
bool drop_down_is_open(const DropDownPopup&);
void drop_down_update_size(DropDownPopup&);
void drop_down_on_closed(DropDownPopup&, rust::Box<UnitCb>);

// ---- clipboard (mode: 0 clipboard, 1 selection) ----
void clipboard_set_text(rust::Str text, int32_t mode);
void clipboard_request_text(int32_t mode, rust::Box<StrCb> callback);
void clipboard_set_mime_data(rust::Vec<MimeEntry> entries, int32_t mode);
void clipboard_clear(int32_t mode);
rust::Vec<rust::String> clipboard_mime_types(int32_t mode);
bool clipboard_has_text(int32_t mode);
void clipboard_request_data(rust::Str mime_type, int32_t mode, rust::Box<DataCb> callback);
bool clipboard_owns_data(int32_t mode);
bool clipboard_supports_selection();
void clipboard_on_changed(rust::Box<IntCb> callback);

// ---- drag and drop ----
// Returns whether the drag started. Actions: 1 copy, 2 move, 4 ask.
bool view_start_drag(View&, rust::Vec<rust::String> mime_types, rust::Box<DragDataCb> data, uint32_t actions,
                     double hot_x, double hot_y, std::unique_ptr<cutefish::ui::Bitmap> icon, double icon_scale,
                     bool has_finished, rust::Box<IntCb> on_finished, bool has_ended, rust::Box<IntBoolCb> on_ended);
std::unique_ptr<View> make_file_drop_area();
void drop_area_set_filter(View&, rust::Box<UrlPred>);
void drop_area_on_dropped(View&, rust::Box<StrListCb>);
void drop_area_on_contains_drag_changed(View&, rust::Box<UnitCb>);
void drop_area_set_action(View&, uint32_t action);
bool drop_area_contains_drag(const View&);

// ---- subsurface ----
std::unique_ptr<Subsurface> make_subsurface(Window&, int32_t stacking);
bool subsurface_is_valid(const Subsurface&);
void subsurface_set_geometry(Subsurface&, double x, double y, double w, double h);
rust::Vec<double> subsurface_geometry(const Subsurface&);
void subsurface_set_opaque(Subsurface&, bool);
void subsurface_set_stacking(Subsurface&, int32_t);
void subsurface_set_buffer_scale(Subsurface&, double);
void subsurface_on_resize(Subsurface&, rust::Box<IntIntCb>);
void subsurface_set_resize_timeout(Subsurface&, int32_t ms);
size_t subsurface_get_proc_address(rust::Str name);
size_t subsurface_egl_display(const Subsurface&);
size_t subsurface_wayland_display();
bool subsurface_make_current(Subsurface&);
bool subsurface_make_current_with(Subsurface&, size_t egl_context);
void subsurface_done_current(Subsurface&);
rust::Vec<int32_t> subsurface_begin_frame(Subsurface&);
rust::Vec<int32_t> subsurface_begin_frame_with(Subsurface&, size_t egl_context);
bool subsurface_end_frame(Subsurface&);
bool subsurface_wait_for_frame(Subsurface&, int32_t timeout_ms);
void subsurface_wake_up(Subsurface&);

} // namespace cutefish_rs_popups
