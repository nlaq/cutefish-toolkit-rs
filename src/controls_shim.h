#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/button.h"
#include "ui/check_box.h"
#include "ui/combo_box.h"
#include "ui/header_button.h"
#include "ui/header_button_group.h"
#include "ui/label.h"
#include "ui/navigation_buttons.h"
#include "ui/round_image_button.h"
#include "ui/row_combo_box.h"
#include "ui/scroll_bar.h"
#include "ui/search_field.h"
#include "ui/segmented_control.h"
#include "ui/slider.h"
#include "ui/styled_label.h"
#include "ui/switch.h"
#include "ui/text_area.h"
#include "ui/text_field.h"
#include "ui/view.h"

namespace cutefish_rs_controls {

using cutefish::ui::View;
using cutefish::ui::ButtonGroup;

struct UnitCb;
struct BoolCb;
struct IntCb;
struct F64Cb;
struct StrPred;
struct ValueText;
struct SpanData;

// ---- constructors (kind: see Rust `Kind`) ----
std::unique_ptr<View> make(int32_t kind, rust::Str text);
std::unique_ptr<View> make_scroll_bar(int32_t orientation);
std::unique_ptr<View> make_round_image_button(rust::Str icon, double size);
std::unique_ptr<View> make_header_button(rust::Str artwork, double size);
std::unique_ptr<View> make_segmented(rust::Vec<rust::String> items, int32_t style);

// ---- Label / StyledLabel ----
void label_set_font_features(View&, rust::Vec<rust::String> names, rust::Vec<int32_t> values);
void label_set_font_family(View&, rust::Str family);
void label_set_color(View&, bool has, uint32_t argb);
void label_set_fades_when_disabled(View&, bool);
void label_set_subpixel(View&, bool);
void label_set_letter_spacing(View&, double);
void label_set_wrap(View&, bool);
void label_set_wrap_anywhere(View&, bool);
void label_set_fixed_line_height(View&, double);
void label_set_elide(View&, int32_t);
void label_set_max_lines(View&, int32_t);
void label_set_alignment(View&, int32_t);
void label_set_vertically_centered(View&, bool);
void label_set_spans(View&, rust::Vec<SpanData> spans);
rust::String label_text(const View&);
size_t label_line_count(const View&);
// [width, top, baseline, height], empty when the line does not exist.
rust::Vec<double> label_line_geometry(const View&, size_t line);
rust::String label_link_at(const View&, double x, double y);
bool label_is_elided(const View&);
rust::String label_shown_text(const View&);
double label_baseline_offset(const View&);
void styled_label_set_style(View&, int32_t style, uint32_t argb);
int32_t styled_label_style(const View&);

// ---- TextField / SearchField ----
rust::String field_text(const View&);
void field_set_text(View&, rust::Str);
void field_set_placeholder(View&, rust::Str);
void field_set_echo_mode(View&, int32_t);
int32_t field_echo_mode(const View&);
void field_set_read_only(View&, bool);
bool field_is_read_only(const View&);
void field_set_input_purpose(View&, int32_t);
void field_set_input_hints(View&, uint32_t);
void field_set_max_length(View&, size_t);
void field_set_validator(View&, rust::Box<StrPred>);
void field_set_font_size(View&, double);
void field_set_font_weight(View&, int32_t);
void field_set_font_family(View&, rust::Str);
void field_set_centered(View&, bool);
void field_set_right_aligned(View&, bool);
void field_set_text_margins(View&, double, double);
void field_set_frame_visible(View&, bool);
void field_set_fades_when_disabled(View&, bool);
void field_set_text_color(View&, bool has, uint32_t argb);
void field_set_placeholder_color(View&, bool has, uint32_t argb);
void field_set_selection_colors(View&, bool has_bg, uint32_t bg, bool has_text, uint32_t text);
void field_set_password_character(View&, rust::Str);
void field_set_caret_width(View&, double);
void field_set_cursor_flash_time(View&, int32_t);
void field_set_select_by_mouse(View&, bool);
void field_set_clipboard_enabled(View&, bool);
void field_set_context_menu_enabled(View&, bool);
void field_clear(View&);
size_t field_cursor(const View&);
void field_set_cursor(View&, size_t);
void field_select(View&, size_t anchor, size_t cursor);
void field_select_all(View&);
bool field_has_selection(const View&);
rust::String field_selected_text(const View&);
rust::String field_preedit(const View&);
void field_edit_action(View&, int32_t action);
double field_baseline(const View&);
void field_on_text_changed(View&, rust::Box<UnitCb>);
void field_on_text_edited(View&, rust::Box<UnitCb>);
void field_on_accepted(View&, rust::Box<UnitCb>);
void field_on_editing_finished(View&, rust::Box<UnitCb>);
void search_set_fill(View&, bool has, uint32_t argb);
void search_set_icon_metrics(View&, double inset, double gap, double hit_margin);
void search_set_glyph_color(View&, bool has, uint32_t argb);

// ---- TextArea ----
rust::String area_text(const View&);
void area_set_text(View&, rust::Str);
void area_set_placeholder(View&, rust::Str);
void area_set_read_only(View&, bool);
bool area_is_read_only(const View&);
void area_set_wrap_mode(View&, int32_t);
void area_set_padding(View&, double, double, double, double);
void area_set_frame_visible(View&, bool);
void area_set_font_size(View&, double);
void area_set_font(View&, rust::Str family, double size, int32_t weight);
void area_set_alignment(View&, int32_t);
void area_set_vertically_centered(View&, bool);
void area_set_text_color(View&, bool has, uint32_t argb);
void area_set_selection_colors(View&, bool has_bg, uint32_t bg, bool has_text, uint32_t text);
void area_set_persistent_selection(View&, bool);
size_t area_cursor(const View&);
void area_set_cursor(View&, size_t);
void area_select(View&, size_t anchor, size_t cursor);
void area_select_all(View&);
bool area_has_selection(const View&);
rust::String area_selected_text(const View&);
rust::String area_preedit(const View&);
void area_edit_action(View&, int32_t action);
double area_height_for_width(const View&, double width);
void area_on_text_changed(View&, rust::Box<UnitCb>);

// ---- toggles: CheckBox, RadioButton, Switch ----
void toggle_set_text(View&, rust::Str);
rust::String toggle_text(const View&);
void toggle_set_padding(View&, double, double, double, double);
bool toggle_is_checked(const View&);
void toggle_set_checked(View&, bool);
void toggle_on_toggled(View&, rust::Box<BoolCb>);

// ---- RadioGroup ----
std::unique_ptr<ButtonGroup> group_new();
void group_add(ButtonGroup&, View&);
void group_remove(ButtonGroup&, View&);
int32_t group_checked_index(const ButtonGroup&);
void group_on_changed(ButtonGroup&, rust::Box<IntCb>);

// ---- Slider ----
void slider_set_range(View&, double, double);
void slider_set_step(View&, double);
void slider_set_stepped(View&, bool);
void slider_set_snap_mode(View&, int32_t);
double slider_value(const View&);
void slider_set_value(View&, double);
void slider_set_value_tool_tip(View&, rust::Box<ValueText>);
bool slider_is_pressed(const View&);
void slider_on_moved(View&, rust::Box<F64Cb>);
void slider_on_pressed_changed(View&, rust::Box<UnitCb>);

// ---- SegmentedControl ----
void seg_set_items(View&, rust::Vec<rust::String>);
size_t seg_count(const View&);
int32_t seg_current(const View&);
void seg_set_current(View&, int32_t, bool animated);
bool seg_is_gliding(const View&);
rust::Vec<double> seg_plate_rect(const View&);
void seg_set_content_height(View&, double);
void seg_set_plate_inset(View&, double);
void seg_set_font_size(View&, double);
void seg_set_track_color(View&, bool has, uint32_t argb);
double seg_padding(const View&);
double seg_implicit_item_width(const View&, size_t);
void seg_on_current_changed(View&, rust::Box<IntCb>);

// ---- ComboBox ----
void combo_set_items(View&, rust::Vec<rust::String>);
rust::Vec<rust::String> combo_items(const View&);
int32_t combo_current(const View&);
void combo_set_current(View&, int32_t);
rust::String combo_current_text(const View&);
void combo_set_item_icons(View&, rust::Vec<rust::String>);
void combo_set_font_preview(View&, bool);
bool combo_is_menu_open(const View&);
void combo_set_editable(View&, bool);
bool combo_is_editable(const View&);
rust::String combo_edit_text(const View&);
void combo_set_edit_text(View&, rust::Str);
View* combo_field(View&);
void combo_on_activated(View&, rust::Box<IntCb>);
void combo_on_accepted(View&, rust::Box<UnitCb>);
void combo_on_edit_text_changed(View&, rust::Box<UnitCb>);
void combo_on_focus_lost(View&, rust::Box<UnitCb>);

// ---- RowComboBox ----
void row_combo_set_items(View&, rust::Vec<rust::String> texts, rust::Vec<rust::String> icons);
int32_t row_combo_count(const View&);
int32_t row_combo_current(const View&);
void row_combo_set_current(View&, int32_t);
rust::String row_combo_current_text(const View&);
void row_combo_set_display_text(View&, bool has, rust::Str text);
void row_combo_set_font_preview(View&, bool);
double row_combo_trailing_overhang(const View&);
void row_combo_on_activated(View&, rust::Box<IntCb>);

// ---- ScrollBar ----
void scrollbar_set_range(View&, double viewport, double content, double position);
void scrollbar_set_moving(View&, bool);
void scrollbar_set_always_shown(View&, bool);
void scrollbar_set_padding(View&, double start, double end);
bool scrollbar_is_needed(const View&);
void scrollbar_set_dark_mode(View&, int32_t mode);
void scrollbar_on_position_requested(View&, rust::Box<F64Cb>);

// ---- RoundImageButton ----
void rib_set_button_size(View&, double);
double rib_button_size(const View&);
void rib_set_icon_margins(View&, double);
void rib_set_icon_size(View&, double);
double rib_icon_size(const View&);
void rib_set_icon_offset(View&, double, double);
void rib_set_icon_name(View&, rust::Str);
rust::String rib_icon_name(const View&);
void rib_set_source(View&, rust::Str);
rust::String rib_source(const View&);
void rib_set_icon_color(View&, bool has, uint32_t argb);
void rib_set_background_color(View&, bool has, uint32_t argb);
void rib_set_hovered_color(View&, bool has, uint32_t argb);
void rib_set_pressed_color(View&, bool has, uint32_t argb);
void rib_set_highlighted(View&, bool);
bool rib_is_highlighted(const View&);
void rib_set_checked(View&, bool);
bool rib_is_checked(const View&);
void rib_set_icon_opacity(View&, bool has, double opacity);
bool rib_is_pressed(const View&);
void rib_on_clicked(View&, rust::Box<UnitCb>);

// ---- HeaderButton / HeaderButtonGroup / NavigationButtons ----
void hb_set_artwork(View&, rust::Str);
rust::String hb_artwork(const View&);
void hb_set_glyph(View&, rust::Str name, double size);
void hb_set_checked(View&, bool);
bool hb_is_checked(const View&);
void hb_set_highlighted(View&, bool);
void hb_set_plate_alphas(View&, double light_hover, double light_press, double dark_hover, double dark_press);
void hb_set_glyph_color(View&, bool has, uint32_t argb);
void hb_set_window_control(View&, bool);
void hb_set_group_hovered(View&, bool);
void hb_set_segment(View&, bool);
void hb_on_clicked(View&, rust::Box<UnitCb>);
View* hbg_add_button(View&, rust::Str glyph, double glyph_size);
size_t hbg_count(const View&);
View* hbg_button(View&, size_t index);
View* nav_back(View&);
View* nav_forward(View&);

} // namespace cutefish_rs_controls
