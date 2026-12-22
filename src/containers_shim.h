#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/cell_layout.h"
#include "ui/header_backdrop.h"
#include "ui/icon_image.h"
#include "ui/image_view.h"
#include "ui/layout.h"
#include "ui/list_view.h"
#include "ui/scroll_view.h"
#include "ui/sidebar_divider.h"
#include "ui/view.h"
#include "ui/window_header.h"
#include "ui/window_tab_bar.h"
#include "ui/zoomable_image_view.h"

namespace cutefish_rs_containers {

using cutefish::ui::View;

struct UnitCb;
struct F64Cb;
struct IntCb;
struct IntIntCb;
struct IntPointCb;
struct IntStrCb;
struct PointCb;
struct FactoryCb;
struct BindCb;

// ---- constructors (kind: see Rust `Kind`) ----
std::unique_ptr<View> make(int32_t kind, int32_t a, int32_t b);
std::unique_ptr<View> make_sidebar_divider(double minimum, double maximum, double default_width);
std::unique_ptr<View> make_window_header(double height);
std::unique_ptr<View> make_image_view(rust::Str path);
std::unique_ptr<View> make_icon_image(rust::Str name, int32_t pixels);

// ---- the View base API ----
rust::String view_name(const View&);
void view_set_name(View&, rust::Str);
size_t view_child_count(const View&);
View* view_child_at(View&, size_t index);
// Takes the child out of its parent and returns it, with its subtree.
std::unique_ptr<View> view_take_child(View& parent, View& child);
void view_raise_child(View& parent, View& child);
rust::Vec<double> view_geometry(const View&);
void view_set_geometry(View&, double x, double y, double width, double height);
bool view_is_visible(const View&);
bool view_clips_children(const View&);
void view_set_clips_children(View&, bool);
void view_set_child_clip_radius(View&, double);
double view_opacity(const View&);
void view_set_opacity(View&, double);
rust::Vec<double> view_transform(const View&);
void view_set_transform(View&, double tx, double ty, double scale);
bool view_has_opaque_layer(const View&);
void view_set_opaque_layer(View&, bool);
bool view_keeps_layer_on_resize(const View&);
void view_set_keeps_layer_on_resize(View&, bool);
void view_scroll_painted(View&, double x, double y, double width, double height, double dx, double dy);
rust::Vec<double> view_visual_rect(const View&);
bool view_is_enabled(const View&);
bool view_is_layered(const View&);
bool view_accepts_focus(const View&);
bool view_has_focus(const View&);
bool view_has_visible_focus(const View&);
void view_set_focus(View&, int32_t reason);
void view_set_click_focus_only(View&, bool);
bool view_is_click_focus_only(const View&);
void view_set_moves_window(View&, bool);
bool view_moves_window(const View&);
void view_set_cursor_shape(View&, int32_t shape);
int32_t view_cursor_shape(const View&);
// Fields in the order of Rust's `LayoutHints::to_array`.
rust::Vec<double> view_layout_hints(const View&);
void view_set_layout_hints(View&, rust::Slice<const double> hints);
rust::Vec<double> view_size_hint(const View&);
double view_height_for_width(const View&, double width);
rust::Vec<double> view_preferred_size(const View&);
void view_request_layout(View&);
void view_request_paint(View&);
void view_request_paint_rect(View&, double x, double y, double width, double height);
uint64_t view_measurement_generation(const View&);
rust::Vec<double> view_map_from_window(const View&, double x, double y);
rust::Vec<double> view_map_to_window(const View&, double x, double y);
void view_set_tracks_hover(View&, bool);
bool view_tracks_hover(const View&);
bool view_is_hovered(const View&);

// ---- BoxLayout (Column, Row) ----
double box_spacing(const View&);
rust::Vec<double> box_margins(const View&);
bool box_is_vertical(const View&);
View* box_add_stretch(View&, double stretch);

// ---- Grid ----
void grid_set_columns(View&, int32_t);
int32_t grid_columns(const View&);
void grid_set_column_spacing(View&, double);
void grid_set_row_spacing(View&, double);
void grid_set_margins(View&, double l, double t, double r, double b);

// ---- CellLayout: RowLayout, ColumnLayout, GridLayout ----
void cell_set_spacing(View&, double);
void cell_set_row_spacing(View&, double);
void cell_set_column_spacing(View&, double);
void cell_set_padding(View&, double l, double t, double r, double b);
rust::Vec<double> cell_padding(const View&);
rust::Vec<double> cell_horizontal_extent(const View&);
rust::Vec<double> cell_vertical_extent(const View&, double width);
void cell_set_columns(View&, int32_t);

// ---- ScrollView, ListView, ZoomableImageView ----
void scroll_set_content(View&, std::unique_ptr<View> content);
View* scroll_content(View&);
void scroll_set_directions(View&, bool horizontal, bool vertical);
void scroll_set_elastic(View&, bool);
void scroll_set_paged(View&, bool);
void scroll_set_vertical_bar_padding(View&, double top, double bottom);
void scroll_set_corner_radius(View&, double);
void scroll_set_bottom_corner_radius(View&, double);
void scroll_set_bars_below_content(View&, bool);
void scroll_set_vertical_bar_policy(View&, int32_t policy);
rust::Vec<double> scroll_position(const View&);
void scroll_set_position(View&, double x, double y);
void scroll_ensure_visible(View&, double x, double y, double width, double height);
rust::Vec<double> scroll_content_size(const View&);
void scroll_on_scrolled(View&, rust::Box<UnitCb>);

// ---- ListView ----
void list_set_factory(View&, rust::Box<FactoryCb> create, rust::Box<BindCb> bind);
void list_set_row_count(View&, size_t);
size_t list_row_count(const View&);
void list_set_row_height(View&, double);
double list_row_height(const View&);
void list_set_spacing(View&, double);
void list_set_margins(View&, double l, double t, double r, double b);
void list_reload(View&);
View* list_item_for_row(View&, size_t row);
rust::Vec<double> list_row_rect(const View&, size_t row);
void list_scroll_to_row(View&, size_t row);

// ---- HeaderBackdrop ----
// Adds the backdrop to the scroll view's parent, over the view, and returns it.
View* backdrop_add(View& parent, View& scroll, int32_t edge);
void backdrop_set_separator_visible(View&, bool);
void backdrop_set_base_color(View&, bool has, uint32_t argb);
void backdrop_set_tint_color(View&, bool has, uint32_t argb);

// ---- SidebarDivider ----
double divider_minimum_width(const View&);
double divider_maximum_width(const View&);
double divider_default_width(const View&);
void divider_set_sidebar_width(View&, double);
double divider_sidebar_width(const View&);
void divider_on_resized(View&, rust::Box<F64Cb>);
void divider_on_finished(View&, rust::Box<F64Cb>);

// ---- WindowTabBar ----
int32_t tabs_count(const View&);
void tabs_insert(View&, int32_t index, rust::Str title);
void tabs_remove(View&, int32_t index);
void tabs_move(View&, int32_t from, int32_t to);
void tabs_set_title(View&, int32_t index, rust::Str title);
rust::String tabs_title(const View&, int32_t index);
void tabs_set_modified(View&, int32_t index, bool modified);
int32_t tabs_current(const View&);
void tabs_set_current(View&, int32_t index);
void tabs_set_text_color(View&, bool has, uint32_t argb);
// mode: -1 follows the system, 0 light, 1 dark.
void tabs_set_dark_mode(View&, int32_t mode);
void tabs_set_tab_width_range(View&, double minimum, double maximum);
void tabs_set_track_insets(View&, double l, double t, double r, double b);
void tabs_set_pressed_feedback(View&, bool);
void tabs_set_lone_tab_draggable(View&, bool);
void tabs_set_spring_load_index(View&, int32_t);
double tabs_track_width(const View&);
rust::Vec<double> tabs_tab_rect(const View&, int32_t index);
int32_t tabs_index_at(const View&, double x, double y);
void tabs_start_rename(View&, int32_t index);
void tabs_begin_incoming(View&, rust::Str title, double x);
void tabs_set_incoming_x(View&, double x);
void tabs_end_incoming(View&, bool dropped);
int32_t tabs_incoming_index(const View&);
void tabs_cancel_detach(View&);
void tabs_on_current_changed(View&, rust::Box<IntCb>);
void tabs_on_close_requested(View&, rust::Box<IntCb>);
void tabs_on_move_requested(View&, rust::Box<IntIntCb>);
void tabs_on_detach_requested(View&, rust::Box<IntPointCb>);
void tabs_on_rename_requested(View&, rust::Box<IntStrCb>);
void tabs_on_context_menu_requested(View&, rust::Box<IntPointCb>);

// ---- WindowHeader ----
void header_set_content(View&, std::unique_ptr<View> content);
View* header_content(View&);
void header_set_minimize_visible(View&, bool);
void header_set_maximize_visible(View&, bool);
void header_set_minimize_enabled(View&, bool);
void header_set_maximize_enabled(View&, bool);
void header_set_close_visible(View&, bool);
void header_toggle_maximized(View&);
void header_set_close_only(View&, bool);
void header_set_button_margin(View&, double);
void header_set_buttons_centered(View&, bool);
void header_set_button_size(View&, double);
void header_set_content_under_buttons(View&, bool);
double header_leading_inset(const View&);
double header_buttons_top(const View&);

// ---- ImageView ----
void image_set_source(View&, rust::Str);
rust::String image_source(const View&);
void image_set_thumbnail(View&, bool);
// premultiplied or straight ARGB32, row-major, `stride` in pixels.
void image_set_pixels(View&, int32_t width, int32_t height, rust::Slice<const uint32_t> argb,
                      size_t stride, bool premultiplied, double device_pixel_ratio);
void image_set_fill_mode(View&, int32_t);
int32_t image_fill_mode(const View&);
void image_set_source_size(View&, double width, double height);
void image_set_auto_transform(View&, bool);
void image_set_corner_radius(View&, double radius, bool continuous);
void image_set_smooth(View&, bool);
void image_set_mipmap(View&, bool);
void image_set_quarter_turns(View&, int32_t);
void image_set_rendering(View&, int32_t);
void image_on_status_changed(View&, rust::Box<IntCb>);
int32_t image_status(const View&);

// ---- IconImage ----
void icon_set_name(View&, rust::Str);
rust::String icon_name(const View&);
void icon_set_pixels(View&, int32_t);
void icon_set_fallback_name(View&, rust::Str);
bool icon_preload(rust::Str name, int32_t pixels);

// ---- ZoomableImageView ----
void zoom_set_image(View&, rust::Str path, bool readable, int32_t width, int32_t height,
                    bool animated, bool vector, double prepared_width, double prepared_height,
                    double ratio);
bool zoom_is_loading(const View&);
bool zoom_has_failed(const View&);
bool zoom_is_zoomed(const View&);
double zoom_zoom(const View&);
rust::Vec<double> zoom_image_point(const View&, double x, double y);
void zoom_set_quarter_turns(View&, int32_t);
int32_t zoom_quarter_turns(const View&);
void zoom_set_zoom_and_position(View&, double zoom, double x, double y);
void zoom_zoom_by(View&, double factor, double x, double y, bool animate);
void zoom_zoom_to(View&, double target, double x, double y, bool animate);
void zoom_zoom_to_fit(View&);
void zoom_zoom_to_actual_size(View&);
rust::Vec<double> zoom_center(const View&);
void zoom_set_top_inset(View&, double);
double zoom_top_inset(const View&);
void zoom_on_status_changed(View&, rust::Box<UnitCb>);
void zoom_on_context_menu_requested(View&, rust::Box<PointCb>);

} // namespace cutefish_rs_containers
