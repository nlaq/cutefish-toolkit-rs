#include "cutefish-toolkit/src/containers.rs.h"

#include <functional>
#include <memory>
#include <optional>
#include <string>
#include <vector>

namespace cutefish_rs_containers {

namespace ui = cutefish::ui;

namespace {

std::string str(rust::Str s) { return std::string(s.data(), s.size()); }
rust::String rs(const std::string& s) { return rust::String(s); }

rust::Vec<double> nums(std::initializer_list<double> values)
{
    rust::Vec<double> out;
    for (double v : values)
        out.push_back(v);
    return out;
}

rust::Vec<double> rect_vec(const ui::RectF& r) { return nums({r.x, r.y, r.width, r.height}); }
rust::Vec<double> margins_vec(const ui::Margins& m) { return nums({m.left, m.top, m.right, m.bottom}); }
ui::Margins margins(double l, double t, double r, double b)
{
    ui::Margins m;
    m.left = l;
    m.top = t;
    m.right = r;
    m.bottom = b;
    return m;
}

std::optional<ui::ColorRecipe> recipe(bool has, uint32_t argb)
{
    if (!has)
        return std::nullopt;
    return ui::ColorRecipe(ui::Color::fromArgb(argb));
}

template<typename Cb, typename Call, typename... Args>
auto wrap(rust::Box<Cb> box, Call call)
{
    auto shared = std::make_shared<rust::Box<Cb>>(std::move(box));
    return [shared, call](Args... args) { return call(**shared, args...); };
}

#define NON(T) if (auto* self = dynamic_cast<ui::T*>(&view))
#define CON(T) if (auto* self = dynamic_cast<const ui::T*>(&view))

// The containers whose children are all added by the caller. The other views here keep
// internal children (scroll bars, row holders) that the safe layer must never take out.
bool plain_container(const ui::View& view)
{
    return dynamic_cast<const ui::BoxLayout*>(&view) || dynamic_cast<const ui::Grid*>(&view)
        || dynamic_cast<const ui::CellLayout*>(&view);
}

} // namespace

// ---- constructors ----

std::unique_ptr<View> make(int32_t kind, int32_t a, int32_t)
{
    switch (kind) {
    case 0: return std::make_unique<ui::Grid>(a);
    case 1: return std::make_unique<ui::RowLayout>();
    case 2: return std::make_unique<ui::ColumnLayout>();
    case 3: return std::make_unique<ui::GridLayout>(a);
    case 4: return std::make_unique<ui::ScrollView>();
    case 5: return std::make_unique<ui::ListView>();
    case 6: return std::make_unique<ui::WindowTabBar>();
    case 7: return std::make_unique<ui::ZoomableImageView>();
    default: return nullptr;
    }
}

std::unique_ptr<View> make_sidebar_divider(double minimum, double maximum, double default_width)
{
    return std::make_unique<ui::SidebarDivider>(minimum, maximum, default_width);
}
std::unique_ptr<View> make_window_header(double height) { return std::make_unique<ui::WindowHeader>(height); }
std::unique_ptr<View> make_image_view(rust::Str path) { return std::make_unique<ui::ImageView>(str(path)); }
std::unique_ptr<View> make_icon_image(rust::Str name, int32_t pixels)
{
    return std::make_unique<ui::IconImage>(str(name), pixels);
}

// ---- View base ----

rust::String view_name(const View& view) { return rs(view.name()); }
void view_set_name(View& view, rust::Str name) { view.setName(str(name)); }
size_t view_child_count(const View& view) { return view.children().size(); }
View* view_child_at(View& view, size_t index)
{
    return index < view.children().size() ? view.children()[index].get() : nullptr;
}

std::unique_ptr<View> view_take_child(View& parent, View& child)
{
    if (!plain_container(parent) || child.parent() != &parent)
        return nullptr;
    // A header backdrop keeps a pointer to its scroll view: that one stays put.
    if (dynamic_cast<ui::ScrollView*>(&child)) {
        for (const auto& sibling : parent.children())
            if (dynamic_cast<ui::HeaderBackdrop*>(sibling.get()))
                return nullptr;
    }
    return parent.takeChild(&child);
}
void view_raise_child(View& parent, View& child)
{
    if (plain_container(parent) && child.parent() == &parent)
        parent.raiseChild(&child);
}

rust::Vec<double> view_geometry(const View& view) { return rect_vec(view.geometry()); }
void view_set_geometry(View& view, double x, double y, double width, double height)
{
    view.setGeometry(ui::RectF{x, y, width, height});
}
bool view_is_visible(const View& view) { return view.isVisible(); }
bool view_clips_children(const View& view) { return view.clipsChildren(); }
void view_set_clips_children(View& view, bool clips) { view.setClipsChildren(clips); }
void view_set_child_clip_radius(View& view, double radius) { view.setChildClipRadius(radius); }
double view_opacity(const View& view) { return view.opacity(); }
void view_set_opacity(View& view, double opacity) { view.setOpacity(opacity); }
rust::Vec<double> view_transform(const View& view)
{
    const auto& t = view.transform();
    return nums({t.translation.x, t.translation.y, t.scale});
}
void view_set_transform(View& view, double tx, double ty, double scale)
{
    ui::Transform t;
    t.translation = ui::PointF{tx, ty};
    t.scale = scale;
    view.setTransform(t);
}
bool view_has_opaque_layer(const View& view) { return view.hasOpaqueLayer(); }
void view_set_opaque_layer(View& view, bool opaque) { view.setOpaqueLayer(opaque); }
bool view_keeps_layer_on_resize(const View& view) { return view.keepsLayerOnResize(); }
void view_set_keeps_layer_on_resize(View& view, bool keeps) { view.setKeepsLayerOnResize(keeps); }
bool view_is_layered(const View& view) { return view.isLayered(); }
void view_scroll_painted(View& view, double x, double y, double width, double height, double dx, double dy)
{
    view.scrollPainted(ui::RectF{x, y, width, height}, dx, dy);
}
rust::Vec<double> view_visual_rect(const View& view) { return rect_vec(view.visualRect()); }
bool view_is_enabled(const View& view) { return view.isEnabled(); }
bool view_accepts_focus(const View& view) { return view.acceptsFocus(); }
bool view_has_focus(const View& view) { return view.hasFocus(); }
bool view_has_visible_focus(const View& view) { return view.hasVisibleFocus(); }
void view_set_focus(View& view, int32_t reason) { view.setFocus(static_cast<ui::FocusReason>(reason)); }
void view_set_click_focus_only(View& view, bool v) { view.setClickFocusOnly(v); }
bool view_is_click_focus_only(const View& view) { return view.isClickFocusOnly(); }
void view_set_moves_window(View& view, bool v) { view.setMovesWindow(v); }
bool view_moves_window(const View& view) { return view.movesWindow(); }
void view_set_cursor_shape(View& view, int32_t shape) { view.setCursorShape(static_cast<ui::CursorShape>(shape)); }
int32_t view_cursor_shape(const View& view) { return static_cast<int32_t>(view.cursorShape()); }

rust::Vec<double> view_layout_hints(const View& view)
{
    const auto& h = view.layoutHints();
    return nums({h.fillWidth ? 1.0 : 0.0, h.fillHeight ? 1.0 : 0.0, h.stretch, double(int(h.alignment)),
                 h.preferredWidth, h.preferredHeight, h.minimumWidth, h.minimumHeight, h.maximumWidth,
                 h.maximumHeight, double(int(h.horizontalAlignment)), double(int(h.verticalAlignment)),
                 h.margins.left, h.margins.top, h.margins.right, h.margins.bottom, h.fallbackWidth,
                 h.fallbackHeight});
}
void view_set_layout_hints(View& view, rust::Slice<const double> v)
{
    if (v.size() < 18)
        return;
    ui::LayoutHints h;
    h.fillWidth = v[0] != 0;
    h.fillHeight = v[1] != 0;
    h.stretch = v[2];
    h.alignment = static_cast<ui::Alignment>(int(v[3]));
    h.preferredWidth = v[4];
    h.preferredHeight = v[5];
    h.minimumWidth = v[6];
    h.minimumHeight = v[7];
    h.maximumWidth = v[8];
    h.maximumHeight = v[9];
    h.horizontalAlignment = static_cast<ui::Alignment>(int(v[10]));
    h.verticalAlignment = static_cast<ui::Alignment>(int(v[11]));
    h.margins = margins(v[12], v[13], v[14], v[15]);
    h.fallbackWidth = v[16];
    h.fallbackHeight = v[17];
    view.setLayoutHints(h);
}
rust::Vec<double> view_size_hint(const View& view)
{
    auto s = view.sizeHint();
    return nums({s.width, s.height});
}
double view_height_for_width(const View& view, double width) { return view.heightForWidth(width); }
rust::Vec<double> view_preferred_size(const View& view)
{
    auto s = view.preferredSize();
    return nums({s.width, s.height});
}
void view_request_layout(View& view) { view.requestLayout(); }
void view_request_paint(View& view) { view.requestPaint(); }
void view_request_paint_rect(View& view, double x, double y, double width, double height)
{
    view.requestPaint(ui::RectF{x, y, width, height});
}
uint64_t view_measurement_generation(const View& view) { return view.measurementGeneration(); }
rust::Vec<double> view_map_from_window(const View& view, double x, double y)
{
    auto p = view.mapFromWindow(ui::PointF{x, y});
    return nums({p.x, p.y});
}
rust::Vec<double> view_map_to_window(const View& view, double x, double y)
{
    auto p = view.mapToWindow(ui::PointF{x, y});
    return nums({p.x, p.y});
}
void view_set_tracks_hover(View& view, bool v) { view.setTracksHover(v); }
bool view_tracks_hover(const View& view) { return view.tracksHover(); }
bool view_is_hovered(const View& view) { return view.isHovered(); }

// ---- BoxLayout ----

double box_spacing(const View& view)
{
    CON(BoxLayout) return self->spacing();
    return 0;
}
rust::Vec<double> box_margins(const View& view)
{
    CON(BoxLayout) return margins_vec(self->margins());
    return nums({0, 0, 0, 0});
}
bool box_is_vertical(const View& view)
{
    CON(BoxLayout) return self->direction() == ui::BoxLayout::Direction::Vertical;
    return false;
}
View* box_add_stretch(View& view, double stretch)
{
    NON(BoxLayout) return self->addStretch(stretch);
    return nullptr;
}

// ---- Grid ----

void grid_set_columns(View& view, int32_t n) { NON(Grid) self->setColumns(n); }
int32_t grid_columns(const View& view)
{
    CON(Grid) return self->columns();
    return 0;
}
void grid_set_column_spacing(View& view, double v) { NON(Grid) self->setColumnSpacing(v); }
void grid_set_row_spacing(View& view, double v) { NON(Grid) self->setRowSpacing(v); }
void grid_set_margins(View& view, double l, double t, double r, double b)
{
    NON(Grid) self->setMargins(margins(l, t, r, b));
}

// ---- CellLayout ----

void cell_set_spacing(View& view, double v) { NON(CellLayout) self->setSpacing(v); }
void cell_set_row_spacing(View& view, double v) { NON(CellLayout) self->setRowSpacing(v); }
void cell_set_column_spacing(View& view, double v) { NON(CellLayout) self->setColumnSpacing(v); }
void cell_set_padding(View& view, double l, double t, double r, double b)
{
    NON(CellLayout) self->setPadding(margins(l, t, r, b));
}
rust::Vec<double> cell_padding(const View& view)
{
    CON(CellLayout) return margins_vec(self->padding());
    return nums({0, 0, 0, 0});
}
rust::Vec<double> cell_horizontal_extent(const View& view)
{
    CON(CellLayout)
    {
        auto e = self->horizontalExtent();
        return nums({e.minimum, e.preferred, e.maximum});
    }
    return nums({0, 0, 0});
}
rust::Vec<double> cell_vertical_extent(const View& view, double width)
{
    CON(CellLayout)
    {
        auto e = self->verticalExtent(width);
        return nums({e.minimum, e.preferred, e.maximum});
    }
    return nums({0, 0, 0});
}
void cell_set_columns(View& view, int32_t n) { NON(GridLayout) self->setColumns(n); }

// ---- ScrollView ----

void scroll_set_content(View& view, std::unique_ptr<View> content)
{
    NON(ScrollView) self->setContentView(std::move(content));
}
View* scroll_content(View& view)
{
    NON(ScrollView) return self->contentView();
    return nullptr;
}
void scroll_set_directions(View& view, bool h, bool v) { NON(ScrollView) self->setScrollDirections(h, v); }
void scroll_set_elastic(View& view, bool v) { NON(ScrollView) self->setElastic(v); }
void scroll_set_paged(View& view, bool v) { NON(ScrollView) self->setPaged(v); }
void scroll_set_vertical_bar_padding(View& view, double t, double b) { NON(ScrollView) self->setVerticalBarPadding(t, b); }
void scroll_set_corner_radius(View& view, double v) { NON(ScrollView) self->setCornerRadius(v); }
void scroll_set_bottom_corner_radius(View& view, double v) { NON(ScrollView) self->setBottomCornerRadius(v); }
void scroll_set_bars_below_content(View& view, bool v) { NON(ScrollView) self->setBarsBelowContent(v); }
void scroll_set_vertical_bar_policy(View& view, int32_t p)
{
    NON(ScrollView) self->setVerticalBarPolicy(static_cast<ui::ScrollView::BarPolicy>(p));
}
rust::Vec<double> scroll_position(const View& view)
{
    CON(ScrollView) return nums({self->scrollPosition().x, self->scrollPosition().y});
    return nums({0, 0});
}
void scroll_set_position(View& view, double x, double y) { NON(ScrollView) self->setScrollPosition(ui::PointF{x, y}); }
void scroll_ensure_visible(View& view, double x, double y, double w, double h)
{
    NON(ScrollView) self->ensureVisible(ui::RectF{x, y, w, h});
}
rust::Vec<double> scroll_content_size(const View& view)
{
    CON(ScrollView) return nums({self->contentSize().width, self->contentSize().height});
    return nums({0, 0});
}
void scroll_on_scrolled(View& view, rust::Box<UnitCb> cb)
{
    NON(ScrollView) self->onScrolled = wrap<UnitCb, void (*)(UnitCb&)>(std::move(cb), call_unit);
}

// ---- ListView ----

void list_set_factory(View& view, rust::Box<FactoryCb> create, rust::Box<BindCb> bind)
{
    NON(ListView)
    {
        self->createItem = wrap<FactoryCb, std::unique_ptr<View> (*)(FactoryCb&)>(
            std::move(create), [](FactoryCb& c) -> std::unique_ptr<View> { return call_factory(c); });
        self->bindItem = wrap<BindCb, void (*)(BindCb&, View*, size_t), View*, size_t>(
            std::move(bind), [](BindCb& c, View* item, size_t row) { call_bind(c, *item, row); });
    }
}
void list_set_row_count(View& view, size_t n) { NON(ListView) self->setRowCount(n); }
size_t list_row_count(const View& view)
{
    CON(ListView) return self->rowCount();
    return 0;
}
void list_set_row_height(View& view, double v) { NON(ListView) self->setRowHeight(v); }
double list_row_height(const View& view)
{
    CON(ListView) return self->rowHeight();
    return 0;
}
void list_set_spacing(View& view, double v) { NON(ListView) self->setSpacing(v); }
void list_set_margins(View& view, double l, double t, double r, double b)
{
    NON(ListView) self->setMargins(margins(l, t, r, b));
}
void list_reload(View& view) { NON(ListView) self->reload(); }
View* list_item_for_row(View& view, size_t row)
{
    NON(ListView) return self->itemForRow(row);
    return nullptr;
}
rust::Vec<double> list_row_rect(const View& view, size_t row)
{
    CON(ListView) return rect_vec(self->rowRect(row));
    return nums({0, 0, 0, 0});
}
void list_scroll_to_row(View& view, size_t row) { NON(ListView) self->scrollToRow(row); }

// ---- HeaderBackdrop ----

View* backdrop_add(View& parent, View& scroll, int32_t edge)
{
    auto* sv = dynamic_cast<ui::ScrollView*>(&scroll);
    if (!sv || scroll.parent() != &parent || !plain_container(parent))
        return nullptr;
    return parent.addChild<ui::HeaderBackdrop>(sv, static_cast<ui::HeaderBackdrop::Edge>(edge));
}
void backdrop_set_separator_visible(View& view, bool v) { NON(HeaderBackdrop) self->setSeparatorVisible(v); }
void backdrop_set_base_color(View& view, bool has, uint32_t argb) { NON(HeaderBackdrop) self->setBaseColor(recipe(has, argb)); }
void backdrop_set_tint_color(View& view, bool has, uint32_t argb) { NON(HeaderBackdrop) self->setTintColor(recipe(has, argb)); }

// ---- SidebarDivider ----

double divider_minimum_width(const View& view)
{
    CON(SidebarDivider) return self->minimumWidth();
    return 0;
}
double divider_maximum_width(const View& view)
{
    CON(SidebarDivider) return self->maximumWidth();
    return 0;
}
double divider_default_width(const View& view)
{
    CON(SidebarDivider) return self->defaultWidth();
    return 0;
}
void divider_set_sidebar_width(View& view, double w) { NON(SidebarDivider) self->setSidebarWidth(w); }
double divider_sidebar_width(const View& view)
{
    CON(SidebarDivider) return self->sidebarWidth();
    return 0;
}
void divider_on_resized(View& view, rust::Box<F64Cb> cb)
{
    NON(SidebarDivider) self->onResized = wrap<F64Cb, void (*)(F64Cb&, double), double>(std::move(cb), call_f64);
}
void divider_on_finished(View& view, rust::Box<F64Cb> cb)
{
    NON(SidebarDivider) self->onFinished = wrap<F64Cb, void (*)(F64Cb&, double), double>(std::move(cb), call_f64);
}

// ---- WindowTabBar ----

int32_t tabs_count(const View& view)
{
    CON(WindowTabBar) return self->count();
    return 0;
}
void tabs_insert(View& view, int32_t i, rust::Str title) { NON(WindowTabBar) self->insertTab(i, str(title)); }
void tabs_remove(View& view, int32_t i) { NON(WindowTabBar) self->removeTab(i); }
void tabs_move(View& view, int32_t from, int32_t to) { NON(WindowTabBar) self->moveTab(from, to); }
void tabs_set_title(View& view, int32_t i, rust::Str title) { NON(WindowTabBar) self->setTabTitle(i, str(title)); }
rust::String tabs_title(const View& view, int32_t i)
{
    CON(WindowTabBar)
    {
        if (i >= 0 && i < self->count())
            return rs(self->tabTitle(i));
    }
    return rust::String();
}
void tabs_set_modified(View& view, int32_t i, bool m) { NON(WindowTabBar) self->setTabModified(i, m); }
int32_t tabs_current(const View& view)
{
    CON(WindowTabBar) return self->currentIndex();
    return -1;
}
void tabs_set_current(View& view, int32_t i) { NON(WindowTabBar) self->setCurrentIndex(i); }
void tabs_set_dark_mode(View& view, int32_t mode)
{
    NON(WindowTabBar)
    {
        if (mode < 0)
            self->setDarkMode(std::nullopt);
        else
            self->setDarkMode(mode != 0);
    }
}
void tabs_set_text_color(View& view, bool has, uint32_t argb) { NON(WindowTabBar) self->setTextColor(recipe(has, argb)); }
void tabs_set_tab_width_range(View& view, double a, double b) { NON(WindowTabBar) self->setTabWidthRange(a, b); }
void tabs_set_track_insets(View& view, double l, double t, double r, double b)
{
    NON(WindowTabBar) self->setTrackInsets(margins(l, t, r, b));
}
void tabs_set_pressed_feedback(View& view, bool v) { NON(WindowTabBar) self->setPressedFeedback(v); }
void tabs_set_lone_tab_draggable(View& view, bool v) { NON(WindowTabBar) self->setLoneTabDraggable(v); }
void tabs_set_spring_load_index(View& view, int32_t i) { NON(WindowTabBar) self->setSpringLoadIndex(i); }
double tabs_track_width(const View& view)
{
    CON(WindowTabBar) return self->trackWidth();
    return 0;
}
rust::Vec<double> tabs_tab_rect(const View& view, int32_t i)
{
    CON(WindowTabBar)
    {
        if (i >= 0 && i < self->count())
            return rect_vec(self->tabRect(i));
    }
    return nums({0, 0, 0, 0});
}
int32_t tabs_index_at(const View& view, double x, double y)
{
    CON(WindowTabBar) return self->indexAtPosition(ui::PointF{x, y});
    return -1;
}
void tabs_start_rename(View& view, int32_t i) { NON(WindowTabBar) self->startRename(i); }
void tabs_begin_incoming(View& view, rust::Str title, double x) { NON(WindowTabBar) self->beginIncoming(str(title), x); }
void tabs_set_incoming_x(View& view, double x) { NON(WindowTabBar) self->setIncomingX(x); }
void tabs_end_incoming(View& view, bool dropped) { NON(WindowTabBar) self->endIncoming(dropped); }
int32_t tabs_incoming_index(const View& view)
{
    CON(WindowTabBar) return self->incomingIndex();
    return -1;
}
void tabs_cancel_detach(View& view) { NON(WindowTabBar) self->cancelDetach(); }
void tabs_on_current_changed(View& view, rust::Box<IntCb> cb)
{
    NON(WindowTabBar) self->onCurrentChanged = wrap<IntCb, void (*)(IntCb&, int32_t), int>(std::move(cb), call_int);
}
void tabs_on_close_requested(View& view, rust::Box<IntCb> cb)
{
    NON(WindowTabBar) self->onCloseRequested = wrap<IntCb, void (*)(IntCb&, int32_t), int>(std::move(cb), call_int);
}
void tabs_on_move_requested(View& view, rust::Box<IntIntCb> cb)
{
    NON(WindowTabBar) self->onMoveRequested = wrap<IntIntCb, void (*)(IntIntCb&, int32_t, int32_t), int, int>(
        std::move(cb), call_int_int);
}
void tabs_on_detach_requested(View& view, rust::Box<IntPointCb> cb)
{
    NON(WindowTabBar) self->onDetachRequested = wrap<IntPointCb, void (*)(IntPointCb&, int, ui::PointF), int, ui::PointF>(
        std::move(cb), [](IntPointCb& c, int i, ui::PointF p) { call_int_point(c, i, p.x, p.y); });
}
void tabs_on_rename_requested(View& view, rust::Box<IntStrCb> cb)
{
    NON(WindowTabBar) self->onRenameRequested = wrap<IntStrCb, void (*)(IntStrCb&, int, const std::string&), int, const std::string&>(
        std::move(cb), [](IntStrCb& c, int i, const std::string& s) { call_int_str(c, i, rust::Str(s)); });
}
void tabs_on_context_menu_requested(View& view, rust::Box<IntPointCb> cb)
{
    NON(WindowTabBar) self->onContextMenuRequested = wrap<IntPointCb, void (*)(IntPointCb&, int, ui::PointF), int, ui::PointF>(
        std::move(cb), [](IntPointCb& c, int i, ui::PointF p) { call_int_point(c, i, p.x, p.y); });
}

// ---- WindowHeader ----

void header_set_content(View& view, std::unique_ptr<View> content)
{
    NON(WindowHeader) self->setContentView(std::move(content));
}
View* header_content(View& view)
{
    NON(WindowHeader) return self->contentView();
    return nullptr;
}
void header_set_minimize_visible(View& view, bool v) { NON(WindowHeader) self->setMinimizeVisible(v); }
void header_set_maximize_visible(View& view, bool v) { NON(WindowHeader) self->setMaximizeVisible(v); }
void header_set_minimize_enabled(View& view, bool v) { NON(WindowHeader) self->setMinimizeEnabled(v); }
void header_set_maximize_enabled(View& view, bool v) { NON(WindowHeader) self->setMaximizeEnabled(v); }
void header_set_close_visible(View& view, bool v) { NON(WindowHeader) self->setCloseVisible(v); }
void header_toggle_maximized(View& view) { NON(WindowHeader) self->toggleMaximized(); }
void header_set_close_only(View& view, bool v) { NON(WindowHeader) self->setCloseOnly(v); }
void header_set_button_margin(View& view, double v) { NON(WindowHeader) self->setButtonMargin(v); }
void header_set_buttons_centered(View& view, bool v) { NON(WindowHeader) self->setButtonsCentered(v); }
void header_set_button_size(View& view, double v) { NON(WindowHeader) self->setButtonSize(v); }
void header_set_content_under_buttons(View& view, bool v) { NON(WindowHeader) self->setContentUnderButtons(v); }
double header_leading_inset(const View& view)
{
    CON(WindowHeader) return self->leadingInset();
    return 0;
}
double header_buttons_top(const View& view)
{
    CON(WindowHeader) return self->buttonsTop();
    return 0;
}

// ---- ImageView ----

void image_set_source(View& view, rust::Str path) { NON(ImageView) self->setSource(str(path)); }
rust::String image_source(const View& view)
{
    CON(ImageView) return rs(self->source());
    return rust::String();
}
void image_set_thumbnail(View& view, bool v) { NON(ImageView) self->setThumbnail(v); }
void image_set_pixels(View& view, int32_t width, int32_t height, rust::Slice<const uint32_t> argb, size_t stride,
                      bool premultiplied, double ratio)
{
    NON(ImageView)
    {
        // The slice must cover every row; the safe layer checks this too.
        if (width <= 0 || height <= 0 || stride < size_t(width) || argb.size() < stride * size_t(height - 1) + size_t(width))
            return;
        self->setPixels(width, height, argb.data(), stride, premultiplied, ratio);
    }
}
void image_set_fill_mode(View& view, int32_t m) { NON(ImageView) self->setFillMode(static_cast<ui::ImageView::FillMode>(m)); }
int32_t image_fill_mode(const View& view)
{
    CON(ImageView) return static_cast<int32_t>(self->fillMode());
    return 0;
}
void image_set_source_size(View& view, double w, double h) { NON(ImageView) self->setSourceSize(ui::SizeF{w, h}); }
void image_set_auto_transform(View& view, bool v) { NON(ImageView) self->setAutoTransform(v); }
void image_set_corner_radius(View& view, double radius, bool continuous)
{
    NON(ImageView) self->setCornerRadius(radius, continuous ? ui::Corners::Continuous : ui::Corners::Circular);
}
void image_set_smooth(View& view, bool v) { NON(ImageView) self->setSmooth(v); }
void image_set_mipmap(View& view, bool v) { NON(ImageView) self->setMipmap(v); }
void image_set_quarter_turns(View& view, int32_t n) { NON(ImageView) self->setQuarterTurns(n); }
void image_set_rendering(View& view, int32_t r) { NON(ImageView) self->setRendering(static_cast<ui::ImageView::Rendering>(r)); }
int32_t image_status(const View& view)
{
    CON(ImageView) return static_cast<int32_t>(self->status());
    return 0;
}
void image_on_status_changed(View& view, rust::Box<IntCb> cb)
{
    NON(ImageView)
    {
        auto shared = std::make_shared<rust::Box<IntCb>>(std::move(cb));
        self->onStatusChanged = [shared](ui::ImageView::Status s) { call_int(**shared, static_cast<int32_t>(s)); };
    }
}

// ---- IconImage ----

void icon_set_name(View& view, rust::Str n) { NON(IconImage) self->setName(str(n)); }
rust::String icon_name(const View& view)
{
    CON(IconImage) return rs(self->name());
    return rust::String();
}
void icon_set_pixels(View& view, int32_t p) { NON(IconImage) self->setPixels(p); }
void icon_set_fallback_name(View& view, rust::Str n) { NON(IconImage) self->setFallbackName(str(n)); }
bool icon_preload(rust::Str name, int32_t pixels) { return ui::IconImage::preload(str(name), pixels); }

// ---- ZoomableImageView ----

void zoom_set_image(View& view, rust::Str path, bool readable, int32_t width, int32_t height, bool animated,
                    bool vector, double pw, double ph, double ratio)
{
    NON(ZoomableImageView)
    {
        ui::ImageInfo info;
        info.readable = readable;
        info.width = width;
        info.height = height;
        info.animated = animated;
        info.vector = vector;
        self->setImage(str(path), info, ui::SizeF{pw, ph}, ratio);
    }
}
bool zoom_is_loading(const View& view)
{
    CON(ZoomableImageView) return self->isLoading();
    return false;
}
bool zoom_has_failed(const View& view)
{
    CON(ZoomableImageView) return self->hasFailed();
    return false;
}
bool zoom_is_zoomed(const View& view)
{
    CON(ZoomableImageView) return self->isZoomed();
    return false;
}
double zoom_zoom(const View& view)
{
    CON(ZoomableImageView) return self->zoom();
    return 1;
}
rust::Vec<double> zoom_image_point(const View& view, double x, double y)
{
    CON(ZoomableImageView)
    {
        auto p = self->imagePoint(ui::PointF{x, y});
        return nums({p.x, p.y});
    }
    return nums({0, 0});
}
void zoom_set_quarter_turns(View& view, int32_t n) { NON(ZoomableImageView) self->setQuarterTurns(n); }
int32_t zoom_quarter_turns(const View& view)
{
    CON(ZoomableImageView) return self->quarterTurns();
    return 0;
}
void zoom_set_zoom_and_position(View& view, double zoom, double x, double y)
{
    NON(ZoomableImageView) self->setZoomAndPosition(zoom, ui::PointF{x, y});
}
void zoom_zoom_by(View& view, double f, double x, double y, bool animate)
{
    NON(ZoomableImageView) self->zoomBy(f, ui::PointF{x, y}, animate);
}
void zoom_zoom_to(View& view, double t, double x, double y, bool animate)
{
    NON(ZoomableImageView) self->zoomTo(t, ui::PointF{x, y}, animate);
}
void zoom_zoom_to_fit(View& view) { NON(ZoomableImageView) self->zoomToFit(); }
void zoom_zoom_to_actual_size(View& view) { NON(ZoomableImageView) self->zoomToActualSize(); }
rust::Vec<double> zoom_center(const View& view)
{
    CON(ZoomableImageView)
    {
        auto c = self->center();
        return nums({c.x, c.y});
    }
    return nums({0, 0});
}
void zoom_set_top_inset(View& view, double v) { NON(ZoomableImageView) self->setTopInset(v); }
double zoom_top_inset(const View& view)
{
    CON(ZoomableImageView) return self->topInset();
    return 0;
}
void zoom_on_status_changed(View& view, rust::Box<UnitCb> cb)
{
    NON(ZoomableImageView) self->onStatusChanged = wrap<UnitCb, void (*)(UnitCb&)>(std::move(cb), call_unit);
}
void zoom_on_context_menu_requested(View& view, rust::Box<PointCb> cb)
{
    NON(ZoomableImageView) self->onContextMenuRequested = wrap<PointCb, void (*)(PointCb&, ui::PointF), ui::PointF>(
        std::move(cb), [](PointCb& c, ui::PointF p) { call_point(c, p.x, p.y); });
}

} // namespace cutefish_rs_containers
