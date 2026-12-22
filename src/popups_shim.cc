#include "cutefish-toolkit/src/popups.rs.h"

#include <functional>
#include <memory>
#include <optional>
#include <string>
#include <vector>

namespace cutefish_rs_popups {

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

rust::Vec<rust::String> rust_strings(const std::vector<std::string>& v)
{
    rust::Vec<rust::String> out;
    for (const auto& s : v)
        out.push_back(rust::String(s));
    return out;
}

rust::Vec<uint8_t> bytes(const std::string& s)
{
    rust::Vec<uint8_t> out;
    out.reserve(s.size());
    for (unsigned char c : s)
        out.push_back(c);
    return out;
}

ui::ClipboardMode mode(int32_t m) { return m == 1 ? ui::ClipboardMode::Selection : ui::ClipboardMode::Clipboard; }

ui::PopupPlacement placement(rust::Slice<const double> v)
{
    ui::PopupPlacement p;
    if (v.size() < 12)
        return p;
    p.anchorRect = ui::RectF{v[0], v[1], v[2], v[3]};
    p.anchor = static_cast<ui::PopupAnchor>(int(v[4]));
    p.gravity = static_cast<ui::PopupAnchor>(int(v[5]));
    p.offset = ui::PointF{v[6], v[7]};
    p.flipX = v[8] != 0;
    p.flipY = v[9] != 0;
    p.slide = v[10] != 0;
    p.resize = v[11] != 0;
    return p;
}

std::optional<ui::RectF> opt_rect(bool has, double x, double y, double w, double h)
{
    if (!has)
        return std::nullopt;
    return ui::RectF{x, y, w, h};
}

cutefish::base::Subscription g_clipboard;

#define NON(T) if (auto* self = dynamic_cast<ui::T*>(&view))
#define CON(T) if (auto* self = dynamic_cast<const ui::T*>(&view))

} // namespace

// ---- Menu ----

void menu_popup(Menu& m, Window& window, double x, double y) { m.popup(&window, ui::PointF{x, y}); }
void menu_popup_at(Menu& m, Window& window, double x, double y) { m.popupAt(&window, ui::PointF{x, y}); }
void menu_popup_for(Menu& m, View& view, double gap, bool has_rect, double x, double y, double w, double h,
                    bool from_keyboard)
{
    m.popupFor(&view, gap, opt_rect(has_rect, x, y, w, h), from_keyboard);
}
void menu_close(Menu& m) { m.close(); }
bool menu_is_open(const Menu& m) { return m.isOpen(); }
void menu_clear(Menu& m) { m.clear(); }
void menu_items_changed(Menu& m) { m.itemsChanged(); }
void menu_set_item_text(Menu& m, size_t i, rust::Str t) { m.setItemText(i, str(t)); }
void menu_set_item_visible(Menu& m, size_t i, bool v) { m.setItemVisible(i, v); }
void menu_set_item_state(Menu& m, size_t i, int32_t s) { m.setItemState(i, static_cast<ui::MenuItemState>(s)); }
void menu_set_item_shortcut(Menu& m, size_t i, rust::Str t) { m.setItemShortcut(i, str(t)); }
void menu_set_item_icon(Menu& m, size_t i, rust::Str t) { m.setItemIcon(i, str(t)); }
void menu_set_item_glyph(Menu& m, size_t i, rust::Str t) { m.setItemGlyph(i, str(t)); }
void menu_set_item_font_family(Menu& m, size_t i, rust::Str t) { m.setItemFontFamily(i, str(t)); }
void menu_set_item_maximum_width(Menu& m, size_t i, double w) { m.setItemMaximumWidth(i, w); }
void menu_set_minimum_width(Menu& m, double w) { m.setMinimumWidth(w); }
void menu_set_drop_down(Menu& m, bool v) { m.setDropDown(v); }
void menu_set_arrow(Menu& m, int32_t edge, double x, double y)
{
    m.setArrow(static_cast<ui::BubbleShape::Edge>(edge), ui::PointF{x, y});
}
void menu_set_arrow_size(Menu& m, double width, double length) { m.setArrowSize(width, length); }
void menu_set_continuous_corners(Menu& m, bool v) { m.setContinuousCorners(v); }
void menu_set_available_geometry(Menu& m, bool has, double x, double y, double w, double h)
{
    m.setAvailableGeometry(opt_rect(has, x, y, w, h));
}
rust::Vec<double> menu_implicit_size(Menu& m, Window& window)
{
    auto s = m.implicitSize(&window);
    return nums({s.width, s.height});
}
double menu_minimum_edge_length(const Menu& m) { return m.minimumEdgeLength(); }
void menu_on_closed(Menu& m, rust::Box<UnitCb> cb) { m.onClosed = unit(std::move(cb)); }
void menu_on_about_to_show(Menu& m, rust::Box<UnitCb> cb) { m.onAboutToShow = unit(std::move(cb)); }
void menu_on_navigate_left(Menu& m, rust::Box<UnitCb> cb) { m.onNavigateLeft = unit(std::move(cb)); }
void menu_on_navigate_right(Menu& m, rust::Box<UnitCb> cb) { m.onNavigateRight = unit(std::move(cb)); }

// ---- popup windows ----

std::unique_ptr<Window> popup_window_new(Window& parent, rust::Slice<const double> p, bool grab)
{
    return ui::Window::createPopup(&parent, placement(p), grab);
}
void window_set_popup_placement(Window& w, rust::Slice<const double> p) { w.setPopupPlacement(placement(p)); }
bool window_is_popup(const Window& w) { return w.isPopup(); }

// ---- DropDownPopup ----

std::unique_ptr<DropDownPopup> make_drop_down_popup() { return std::make_unique<DropDownPopup>(); }
void drop_down_set_content(DropDownPopup& d, std::unique_ptr<View> content) { d.setContentView(std::move(content)); }
View* drop_down_content(DropDownPopup& d) { return d.contentView(); }
void drop_down_popup_for(DropDownPopup& d, View& view, double gap, bool has_rect, double x, double y, double w, double h)
{
    d.popupFor(&view, gap, opt_rect(has_rect, x, y, w, h));
}
void drop_down_close(DropDownPopup& d) { d.close(); }
bool drop_down_is_open(const DropDownPopup& d) { return d.isOpen(); }
void drop_down_update_size(DropDownPopup& d) { d.updateSize(); }
void drop_down_on_closed(DropDownPopup& d, rust::Box<UnitCb> cb) { d.onClosed = unit(std::move(cb)); }

// ---- clipboard ----

void clipboard_set_text(rust::Str text, int32_t m) { ui::Clipboard::setText(str(text), mode(m)); }
void clipboard_request_text(int32_t m, rust::Box<StrCb> callback)
{
    ui::Clipboard::requestText(
        wrap<StrCb, void (*)(StrCb&, std::string), std::string>(
            std::move(callback), [](StrCb& c, std::string s) { call_str(c, rust::Str(s)); }),
        mode(m));
}
void clipboard_set_mime_data(rust::Vec<MimeEntry> entries, int32_t m)
{
    ui::MimeData data;
    for (const auto& e : entries)
        data.setData(std::string(e.mime), std::string(reinterpret_cast<const char*>(e.data.data()), e.data.size()));
    ui::Clipboard::setMimeData(data, mode(m));
}
void clipboard_clear(int32_t m) { ui::Clipboard::clear(mode(m)); }
rust::Vec<rust::String> clipboard_mime_types(int32_t m) { return rust_strings(ui::Clipboard::mimeTypes(mode(m))); }
bool clipboard_has_text(int32_t m) { return ui::Clipboard::hasText(mode(m)); }
void clipboard_request_data(rust::Str mime_type, int32_t m, rust::Box<DataCb> callback)
{
    ui::Clipboard::requestData(
        str(mime_type),
        wrap<DataCb, void (*)(DataCb&, std::optional<std::string>), std::optional<std::string>>(
            std::move(callback),
            [](DataCb& c, std::optional<std::string> d) { call_data(c, d.has_value(), bytes(d.value_or(""))); }),
        mode(m));
}
bool clipboard_owns_data(int32_t m) { return ui::Clipboard::ownsData(mode(m)); }
bool clipboard_supports_selection() { return ui::Clipboard::supportsSelection(); }
void clipboard_on_changed(rust::Box<IntCb> callback)
{
    g_clipboard = ui::Clipboard::changed().connect(wrap<IntCb, void (*)(IntCb&, ui::ClipboardMode), ui::ClipboardMode>(
        std::move(callback), [](IntCb& c, ui::ClipboardMode m) { call_int(c, static_cast<int32_t>(m)); }));
}

// ---- drag and drop ----

bool view_start_drag(View& view, rust::Vec<rust::String> mime_types, rust::Box<DragDataCb> data, uint32_t actions,
                     double hot_x, double hot_y, std::unique_ptr<ui::Bitmap> icon, double icon_scale, bool has_finished,
                     rust::Box<IntCb> on_finished, bool has_ended, rust::Box<IntBoolCb> on_ended)
{
    ui::DragSource source;
    for (const auto& t : mime_types)
        source.mimeTypes.emplace_back(std::string(t));
    auto shared = std::make_shared<rust::Box<DragDataCb>>(std::move(data));
    source.data = [shared](const std::string& mime) {
        auto v = call_drag_data(**shared, rust::Str(mime));
        return std::string(reinterpret_cast<const char*>(v.data()), v.size());
    };
    source.actions = actions;
    source.hotSpot = ui::PointF{hot_x, hot_y};
    if (icon)
        source.icon = *icon;
    source.iconScale = icon_scale > 0 ? icon_scale : 1;
    if (has_finished)
        source.onFinished = wrap<IntCb, void (*)(IntCb&, ui::DropAction), ui::DropAction>(
            std::move(on_finished), [](IntCb& c, ui::DropAction a) { call_int(c, int32_t(a)); });
    if (has_ended)
        source.onEnded = wrap<IntBoolCb, void (*)(IntBoolCb&, ui::DropAction, bool), ui::DropAction, bool>(
            std::move(on_ended), [](IntBoolCb& c, ui::DropAction a, bool dropped) { call_int_bool(c, int32_t(a), dropped); });
    return view.startDrag(std::move(source));
}

std::unique_ptr<View> make_file_drop_area() { return std::make_unique<ui::FileDropArea>(); }
void drop_area_set_filter(View& view, rust::Box<UrlPred> cb)
{
    NON(FileDropArea)
    {
        self->filter = wrap<UrlPred, bool (*)(UrlPred&, const std::string&), const std::string&>(
            std::move(cb), [](UrlPred& c, const std::string& s) { return call_str_pred(c, rust::Str(s)); });
    }
}
void drop_area_on_dropped(View& view, rust::Box<StrListCb> cb)
{
    NON(FileDropArea)
    {
        self->onDropped = wrap<StrListCb, void (*)(StrListCb&, const std::vector<std::string>&), const std::vector<std::string>&>(
            std::move(cb), [](StrListCb& c, const std::vector<std::string>& v) { call_str_list(c, rust_strings(v)); });
    }
}
void drop_area_on_contains_drag_changed(View& view, rust::Box<UnitCb> cb)
{
    NON(FileDropArea) self->onContainsDragChanged = unit(std::move(cb));
}
void drop_area_set_action(View& view, uint32_t action) { NON(FileDropArea) self->setAction(action); }
bool drop_area_contains_drag(const View& view)
{
    CON(FileDropArea) return self->containsDrag();
    return false;
}

// ---- subsurface ----

std::unique_ptr<Subsurface> make_subsurface(Window& w, int32_t stacking)
{
    return std::make_unique<Subsurface>(&w, static_cast<Subsurface::Stacking>(stacking));
}
bool subsurface_is_valid(const Subsurface& s) { return s.isValid(); }
void subsurface_set_geometry(Subsurface& s, double x, double y, double w, double h) { s.setGeometry(ui::RectF{x, y, w, h}); }
rust::Vec<double> subsurface_geometry(const Subsurface& s)
{
    auto r = s.geometry();
    return nums({r.x, r.y, r.width, r.height});
}
void subsurface_set_opaque(Subsurface& s, bool v) { s.setOpaque(v); }
void subsurface_set_stacking(Subsurface& s, int32_t v) { s.setStacking(static_cast<Subsurface::Stacking>(v)); }
void subsurface_set_buffer_scale(Subsurface& s, double v) { s.setBufferScale(v); }
void subsurface_on_resize(Subsurface& s, rust::Box<IntIntCb> cb)
{
    s.onResize = wrap<IntIntCb, void (*)(IntIntCb&, cutefish::base::Size), cutefish::base::Size>(
        std::move(cb), [](IntIntCb& c, cutefish::base::Size size) { call_int_int(c, size.width(), size.height()); });
}
void subsurface_set_resize_timeout(Subsurface& s, int32_t ms) { s.resizeTimeoutMs = ms; }
size_t subsurface_get_proc_address(rust::Str name)
{
    return reinterpret_cast<size_t>(Subsurface::getProcAddress(str(name).c_str()));
}
size_t subsurface_egl_display(const Subsurface& s) { return reinterpret_cast<size_t>(s.eglDisplay()); }
size_t subsurface_wayland_display() { return reinterpret_cast<size_t>(Subsurface::waylandDisplay()); }
bool subsurface_make_current(Subsurface& s) { return s.makeCurrent(); }
bool subsurface_make_current_with(Subsurface& s, size_t ctx) { return s.makeCurrent(reinterpret_cast<void*>(ctx)); }
void subsurface_done_current(Subsurface& s) { s.doneCurrent(); }
rust::Vec<int32_t> subsurface_begin_frame(Subsurface& s)
{
    auto size = s.beginFrame();
    rust::Vec<int32_t> out;
    out.push_back(size.width());
    out.push_back(size.height());
    return out;
}
rust::Vec<int32_t> subsurface_begin_frame_with(Subsurface& s, size_t ctx)
{
    auto size = s.beginFrame(reinterpret_cast<void*>(ctx));
    rust::Vec<int32_t> out;
    out.push_back(size.width());
    out.push_back(size.height());
    return out;
}
bool subsurface_end_frame(Subsurface& s) { return s.endFrame(); }
bool subsurface_wait_for_frame(Subsurface& s, int32_t ms) { return s.waitForFrame(ms); }
void subsurface_wake_up(Subsurface& s) { s.wakeUp(); }

} // namespace cutefish_rs_popups
