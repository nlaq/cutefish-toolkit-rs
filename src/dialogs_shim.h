#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/about_dialog.h"
#include "ui/dialog_window.h"
#include "ui/file_chooser.h"
#include "ui/label.h"
#include "ui/status_item.h"
#include "ui/toast.h"
#include "ui/window.h"

namespace cutefish_rs_dialogs {

using cutefish::ui::AboutDialog;
using cutefish::ui::ConfirmDialog;
using cutefish::ui::DialogWindow;
using cutefish::ui::FileChooser;
using cutefish::ui::StatusItem;
using cutefish::ui::Toast;
using cutefish::ui::View;
using cutefish::ui::Window;

struct UnitCb;
struct StrCb;
struct AcceptedCb;
struct FilterData;
struct ChoiceData;
struct PairData;

// ---- views ----
std::unique_ptr<View> make_dialog_button(rust::Str text, bool primary);
std::unique_ptr<View> make_alert_view();
void button_set_text(View&, rust::Str);
void button_set_primary(View&, bool);
void button_set_destructive(View&, bool);
double button_text_width(const View&);
void button_on_clicked(View&, rust::Box<UnitCb>);
View* alert_title(View&);
View* alert_text(View&);
View* alert_cancel(View&);
View* alert_confirm(View&);
void alert_set_text(View&, rust::Str);
void alert_set_cancel_visible(View&, bool);
void alert_set_top_inset(View&, double);

// ---- DialogWindow ----
std::unique_ptr<DialogWindow> make_dialog_window(Window& parent, rust::Str title, double width);
void dialog_set_title(DialogWindow&, rust::Str);
void dialog_set_content(DialogWindow&, std::unique_ptr<View> content);
void dialog_set_back_visible(DialogWindow&, bool);
void dialog_set_close_visible(DialogWindow&, bool);
void dialog_set_height(DialogWindow&, double);
void dialog_set_edge_to_edge(DialogWindow&, bool);
void dialog_show(DialogWindow&);
void dialog_close(DialogWindow&);
void dialog_on_back(DialogWindow&, rust::Box<UnitCb>);
void dialog_on_closed(DialogWindow&, rust::Box<UnitCb>);

// ---- ConfirmDialog ----
std::unique_ptr<ConfirmDialog> make_confirm_dialog(Window& parent, rust::Str title, rust::Str text);
void confirm_set_title(ConfirmDialog&, rust::Str);
void confirm_set_text(ConfirmDialog&, rust::Str);
void confirm_set_confirm_text(ConfirmDialog&, rust::Str);
void confirm_set_cancel_text(ConfirmDialog&, rust::Str);
void confirm_set_destructive(ConfirmDialog&, bool);
void confirm_set_cancel_visible(ConfirmDialog&, bool);
void confirm_show(ConfirmDialog&);
void confirm_on_accepted(ConfirmDialog&, rust::Box<UnitCb>);
void confirm_on_rejected(ConfirmDialog&, rust::Box<UnitCb>);

// ---- AboutDialog ----
std::unique_ptr<AboutDialog> make_about_dialog(Window& parent);
void about_set_name(AboutDialog&, rust::Str);
void about_set_description(AboutDialog&, rust::Str);
void about_set_icon_source(AboutDialog&, rust::Str);
void about_set_link(AboutDialog&, rust::Str);
void about_show(AboutDialog&);
void about_close(AboutDialog&);
bool about_is_shown(const AboutDialog&);
void about_on_link_activated(AboutDialog&, rust::Box<StrCb>);
void about_on_closed(AboutDialog&, rust::Box<UnitCb>);

// ---- FileChooser ----
std::unique_ptr<FileChooser> make_file_chooser(Window& parent);
std::unique_ptr<FileChooser> make_file_chooser_detached();
void chooser_set_mode(FileChooser&, int32_t mode);
void chooser_set_title(FileChooser&, rust::Str);
void chooser_set_accept_label(FileChooser&, rust::Str);
void chooser_set_filters(FileChooser&, rust::Vec<FilterData> filters);
void chooser_set_current_filter(FileChooser&, rust::Str);
void chooser_set_choices(FileChooser&, rust::Vec<ChoiceData> choices);
void chooser_set_current_folder(FileChooser&, rust::Str);
void chooser_set_current_file(FileChooser&, rust::Str);
void chooser_set_modal(FileChooser&, bool);
void chooser_open(FileChooser&);
void chooser_close(FileChooser&);
bool chooser_is_open(const FileChooser&);
rust::Vec<PairData> chooser_chosen_options(const FileChooser&);
void chooser_on_accepted(FileChooser&, rust::Box<AcceptedCb>);
void chooser_on_rejected(FileChooser&, rust::Box<UnitCb>);
FilterData filter_from_name_filter(rust::Str name_filter);

// ---- Toast ----
std::unique_ptr<Toast> make_toast(Window& window);
void toast_show(Toast&, rust::Str message, int64_t timeout_ms, rust::Str action_text, rust::Box<UnitCb> action,
                bool has_action);

// ---- StatusItem ----
bool status_is_supported();
std::unique_ptr<StatusItem> make_status_item();
void status_set_content(StatusItem&, std::unique_ptr<View> content);
void status_set_width(StatusItem&, double);
double status_width(const StatusItem&);
double status_height(const StatusItem&);
double status_maximum_width(const StatusItem&);
void status_set_identifier(StatusItem&, rust::Str);
void status_set_highlighted(StatusItem&, bool);
bool status_is_highlighted(const StatusItem&);
bool status_dark_appearance(const StatusItem&);
uint32_t status_foreground_color(const StatusItem&);
rust::Vec<double> status_screen_rect(const StatusItem&);
void status_show(StatusItem&);
// x, y, width, height, anchor, gravity, offset x, offset y, flip x, flip y, slide, resize
rust::Vec<double> status_popup_placement(const StatusItem&, double gap);
void status_on_configured(StatusItem&, rust::Box<UnitCb>);
void status_on_appearance_changed(StatusItem&, rust::Box<UnitCb>);
void status_on_highlight_changed(StatusItem&, rust::Box<UnitCb>);
void status_on_screen_rect_changed(StatusItem&, rust::Box<UnitCb>);

} // namespace cutefish_rs_dialogs
