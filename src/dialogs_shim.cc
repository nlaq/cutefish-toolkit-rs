#include "cutefish-toolkit/src/dialogs.rs.h"

#include <chrono>
#include <functional>
#include <memory>
#include <string>
#include <vector>

namespace cutefish_rs_dialogs {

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

rust::Vec<rust::String> rust_strings(const std::vector<std::string>& v)
{
    rust::Vec<rust::String> out;
    for (const auto& s : v)
        out.push_back(rust::String(s));
    return out;
}

std::vector<std::string> strings(const rust::Vec<rust::String>& v)
{
    std::vector<std::string> out;
    for (const auto& s : v)
        out.emplace_back(std::string(s));
    return out;
}

#define NON(T) if (auto* self = dynamic_cast<ui::T*>(&view))
#define CON(T) if (auto* self = dynamic_cast<const ui::T*>(&view))

} // namespace

// ---- views ----

std::unique_ptr<View> make_dialog_button(rust::Str t, bool primary)
{
    return std::make_unique<ui::DialogButton>(str(t), primary);
}
std::unique_ptr<View> make_alert_view() { return std::make_unique<ui::AlertView>(); }
void button_set_text(View& view, rust::Str t) { NON(DialogButton) self->setText(str(t)); }
void button_set_primary(View& view, bool v) { NON(DialogButton) self->setPrimary(v); }
void button_set_destructive(View& view, bool v) { NON(DialogButton) self->setDestructive(v); }
double button_text_width(const View& view)
{
    CON(DialogButton) return self->textWidth();
    return 0;
}
void button_on_clicked(View& view, rust::Box<UnitCb> cb) { NON(DialogButton) self->onClicked = unit(std::move(cb)); }
View* alert_title(View& view)
{
    NON(AlertView) return self->title();
    return nullptr;
}
View* alert_text(View& view)
{
    NON(AlertView) return self->text();
    return nullptr;
}
View* alert_cancel(View& view)
{
    NON(AlertView) return self->cancel();
    return nullptr;
}
View* alert_confirm(View& view)
{
    NON(AlertView) return self->confirm();
    return nullptr;
}
void alert_set_text(View& view, rust::Str t) { NON(AlertView) self->setText(str(t)); }
void alert_set_cancel_visible(View& view, bool v) { NON(AlertView) self->setCancelVisible(v); }
void alert_set_top_inset(View& view, double v) { NON(AlertView) self->setTopInset(v); }

// ---- DialogWindow ----

std::unique_ptr<DialogWindow> make_dialog_window(Window& parent, rust::Str title, double width)
{
    return std::make_unique<DialogWindow>(&parent, str(title), width);
}
void dialog_set_title(DialogWindow& d, rust::Str t) { d.setTitle(str(t)); }
void dialog_set_content(DialogWindow& d, std::unique_ptr<View> content) { d.setContentView(std::move(content)); }
void dialog_set_back_visible(DialogWindow& d, bool v) { d.setBackVisible(v); }
void dialog_set_close_visible(DialogWindow& d, bool v) { d.setCloseVisible(v); }
void dialog_set_height(DialogWindow& d, double v) { d.setHeight(v); }
void dialog_set_edge_to_edge(DialogWindow& d, bool v) { d.setEdgeToEdge(v); }
void dialog_show(DialogWindow& d) { d.show(); }
void dialog_close(DialogWindow& d) { d.close(); }
void dialog_on_back(DialogWindow& d, rust::Box<UnitCb> cb) { d.onBack = unit(std::move(cb)); }
void dialog_on_closed(DialogWindow& d, rust::Box<UnitCb> cb) { d.onClosed = unit(std::move(cb)); }

// ---- ConfirmDialog ----

std::unique_ptr<ConfirmDialog> make_confirm_dialog(Window& parent, rust::Str title, rust::Str t)
{
    return std::make_unique<ConfirmDialog>(&parent, str(title), str(t));
}
void confirm_set_title(ConfirmDialog& d, rust::Str t) { d.setTitle(str(t)); }
void confirm_set_text(ConfirmDialog& d, rust::Str t) { d.setText(str(t)); }
void confirm_set_confirm_text(ConfirmDialog& d, rust::Str t) { d.setConfirmText(str(t)); }
void confirm_set_cancel_text(ConfirmDialog& d, rust::Str t) { d.setCancelText(str(t)); }
void confirm_set_destructive(ConfirmDialog& d, bool v) { d.setDestructive(v); }
void confirm_set_cancel_visible(ConfirmDialog& d, bool v) { d.setCancelVisible(v); }
void confirm_show(ConfirmDialog& d) { d.show(); }
void confirm_on_accepted(ConfirmDialog& d, rust::Box<UnitCb> cb) { d.onAccepted = unit(std::move(cb)); }
void confirm_on_rejected(ConfirmDialog& d, rust::Box<UnitCb> cb) { d.onRejected = unit(std::move(cb)); }

// ---- AboutDialog ----

std::unique_ptr<AboutDialog> make_about_dialog(Window& parent) { return std::make_unique<AboutDialog>(&parent); }
void about_set_name(AboutDialog& d, rust::Str t) { d.setName(str(t)); }
void about_set_description(AboutDialog& d, rust::Str t) { d.setDescription(str(t)); }
void about_set_icon_source(AboutDialog& d, rust::Str t) { d.setIconSource(str(t)); }
void about_set_link(AboutDialog& d, rust::Str t) { d.setLink(str(t)); }
void about_show(AboutDialog& d) { d.show(); }
void about_close(AboutDialog& d) { d.close(); }
bool about_is_shown(const AboutDialog& d) { return d.isShown(); }
void about_on_link_activated(AboutDialog& d, rust::Box<StrCb> cb) { d.onLinkActivated = text(std::move(cb)); }
void about_on_closed(AboutDialog& d, rust::Box<UnitCb> cb) { d.onClosed = unit(std::move(cb)); }

// ---- FileChooser ----

std::unique_ptr<FileChooser> make_file_chooser(Window& parent) { return std::make_unique<FileChooser>(&parent); }
std::unique_ptr<FileChooser> make_file_chooser_detached() { return std::make_unique<FileChooser>(nullptr); }
void chooser_set_mode(FileChooser& c, int32_t mode) { c.setMode(static_cast<FileChooser::Mode>(mode)); }
void chooser_set_title(FileChooser& c, rust::Str t) { c.setTitle(str(t)); }
void chooser_set_accept_label(FileChooser& c, rust::Str t) { c.setAcceptLabel(str(t)); }
void chooser_set_filters(FileChooser& c, rust::Vec<FilterData> filters)
{
    std::vector<FileChooser::Filter> out;
    for (const auto& f : filters) {
        FileChooser::Filter filter;
        filter.name = std::string(f.name);
        filter.patterns = strings(f.patterns);
        filter.mimeTypes = strings(f.mime_types);
        out.push_back(std::move(filter));
    }
    c.setFilters(std::move(out));
}
void chooser_set_current_filter(FileChooser& c, rust::Str t) { c.setCurrentFilter(str(t)); }
void chooser_set_choices(FileChooser& c, rust::Vec<ChoiceData> choices)
{
    std::vector<FileChooser::Choice> out;
    for (const auto& ch : choices) {
        FileChooser::Choice choice;
        choice.id = std::string(ch.id);
        choice.label = std::string(ch.label);
        for (size_t i = 0; i < ch.option_ids.size() && i < ch.option_labels.size(); ++i)
            choice.options.emplace_back(std::string(ch.option_ids[i]), std::string(ch.option_labels[i]));
        choice.selected = std::string(ch.selected);
        out.push_back(std::move(choice));
    }
    c.setChoices(std::move(out));
}
void chooser_set_current_folder(FileChooser& c, rust::Str t) { c.setCurrentFolder(str(t)); }
void chooser_set_current_file(FileChooser& c, rust::Str t) { c.setCurrentFile(str(t)); }
void chooser_set_modal(FileChooser& c, bool v) { c.setModal(v); }
void chooser_open(FileChooser& c) { c.open(); }
void chooser_close(FileChooser& c) { c.close(); }
bool chooser_is_open(const FileChooser& c) { return c.isOpen(); }
rust::Vec<PairData> chooser_chosen_options(const FileChooser& c)
{
    rust::Vec<PairData> out;
    for (const auto& [k, v] : c.chosenOptions()) {
        PairData p;
        p.key = rust::String(k);
        p.value = rust::String(v);
        out.push_back(std::move(p));
    }
    return out;
}
void chooser_on_accepted(FileChooser& c, rust::Box<AcceptedCb> cb)
{
    c.onAccepted = wrap<AcceptedCb, void (*)(AcceptedCb&, const std::vector<std::string>&, const std::string&),
                        const std::vector<std::string>&, const std::string&>(
        std::move(cb), [](AcceptedCb& cb, const std::vector<std::string>& paths, const std::string& filter) {
            call_accepted(cb, rust_strings(paths), rust::Str(filter));
        });
}
void chooser_on_rejected(FileChooser& c, rust::Box<UnitCb> cb) { c.onRejected = unit(std::move(cb)); }
FilterData filter_from_name_filter(rust::Str name_filter)
{
    auto f = FileChooser::Filter::fromNameFilter(std::string_view(name_filter.data(), name_filter.size()));
    FilterData d;
    d.name = rust::String(f.name);
    d.patterns = rust_strings(f.patterns);
    d.mime_types = rust_strings(f.mimeTypes);
    return d;
}

// ---- Toast ----

std::unique_ptr<Toast> make_toast(Window& window) { return std::make_unique<Toast>(&window); }
void toast_show(Toast& t, rust::Str message, int64_t timeout_ms, rust::Str action_text, rust::Box<UnitCb> action,
                bool has_action)
{
    t.show(str(message), std::chrono::milliseconds(timeout_ms), str(action_text),
           has_action ? unit(std::move(action)) : std::function<void()>());
}

// ---- StatusItem ----

bool status_is_supported() { return StatusItem::isSupported(); }
std::unique_ptr<StatusItem> make_status_item() { return std::make_unique<StatusItem>(); }
void status_set_content(StatusItem& s, std::unique_ptr<View> content) { s.setContentView(std::move(content)); }
void status_set_width(StatusItem& s, double v) { s.setWidth(v); }
double status_width(const StatusItem& s) { return s.width(); }
double status_height(const StatusItem& s) { return s.height(); }
double status_maximum_width(const StatusItem& s) { return s.maximumWidth(); }
void status_set_identifier(StatusItem& s, rust::Str t) { s.setIdentifier(str(t)); }
void status_set_highlighted(StatusItem& s, bool v) { s.setHighlighted(v); }
bool status_is_highlighted(const StatusItem& s) { return s.isHighlighted(); }
bool status_dark_appearance(const StatusItem& s) { return s.darkAppearance(); }
uint32_t status_foreground_color(const StatusItem& s) { return s.foregroundColor().argb(); }
rust::Vec<double> status_screen_rect(const StatusItem& s)
{
    const auto& r = s.screenRect();
    return nums({r.x, r.y, r.width, r.height});
}
void status_show(StatusItem& s) { s.show(); }
rust::Vec<double> status_popup_placement(const StatusItem& s, double gap)
{
    auto p = s.popupPlacement(gap);
    return nums({p.anchorRect.x, p.anchorRect.y, p.anchorRect.width, p.anchorRect.height, double(int(p.anchor)),
                 double(int(p.gravity)), p.offset.x, p.offset.y, p.flipX ? 1.0 : 0.0, p.flipY ? 1.0 : 0.0,
                 p.slide ? 1.0 : 0.0, p.resize ? 1.0 : 0.0});
}
void status_on_configured(StatusItem& s, rust::Box<UnitCb> cb) { s.onConfigured = unit(std::move(cb)); }
void status_on_appearance_changed(StatusItem& s, rust::Box<UnitCb> cb) { s.onAppearanceChanged = unit(std::move(cb)); }
void status_on_highlight_changed(StatusItem& s, rust::Box<UnitCb> cb) { s.onHighlightChanged = unit(std::move(cb)); }
void status_on_screen_rect_changed(StatusItem& s, rust::Box<UnitCb> cb) { s.onScreenRectChanged = unit(std::move(cb)); }

} // namespace cutefish_rs_dialogs
