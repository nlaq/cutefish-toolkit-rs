#include "cutefish-toolkit/src/controls.rs.h"

#include <functional>
#include <optional>
#include <string>
#include <vector>

namespace cutefish_rs_controls {

namespace ui = cutefish::ui;

namespace {

std::string str(rust::Str s) { return std::string(s.data(), s.size()); }
rust::String rs(const std::string& s) { return rust::String(s); }

std::vector<std::string> strings(const rust::Vec<rust::String>& v)
{
    std::vector<std::string> out;
    out.reserve(v.size());
    for (const auto& s : v)
        out.emplace_back(std::string(s));
    return out;
}

rust::Vec<rust::String> rust_strings(const std::vector<std::string>& v)
{
    rust::Vec<rust::String> out;
    for (const auto& s : v)
        out.push_back(rust::String(s));
    return out;
}

std::optional<ui::ColorRecipe> recipe(bool has, uint32_t argb)
{
    if (!has)
        return std::nullopt;
    return ui::ColorRecipe(ui::Color::fromArgb(argb));
}

std::optional<ui::Color> color(bool has, uint32_t argb)
{
    if (!has)
        return std::nullopt;
    return ui::Color::fromArgb(argb);
}

// std::function must be copyable, a rust::Box is not.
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
std::function<void(bool)> boolean(rust::Box<BoolCb> cb)
{
    return wrap<BoolCb, void (*)(BoolCb&, bool), bool>(std::move(cb), call_bool);
}
std::function<void(int)> integer(rust::Box<IntCb> cb)
{
    return wrap<IntCb, void (*)(IntCb&, int32_t), int>(std::move(cb), [](IntCb& c, int v) { call_int(c, v); });
}
std::function<void(double)> number(rust::Box<F64Cb> cb)
{
    return wrap<F64Cb, void (*)(F64Cb&, double), double>(std::move(cb), call_f64);
}

#define NON(T) if (auto* self = dynamic_cast<ui::T*>(&view))
#define CON(T) if (auto* self = dynamic_cast<const ui::T*>(&view))

} // namespace

// ---------------------------------------------------------------------------------------------

std::unique_ptr<View> make(int32_t kind, rust::Str text)
{
    switch (kind) {
    case 0: return std::make_unique<ui::TextField>(str(text));
    case 1: return std::make_unique<ui::TextArea>(str(text));
    case 2: return std::make_unique<ui::SearchField>(str(text));
    case 3: return std::make_unique<ui::CheckBox>(str(text));
    case 4: return std::make_unique<ui::RadioButton>(str(text));
    case 5: return std::make_unique<ui::Switch>(str(text));
    case 6: return std::make_unique<ui::Slider>();
    case 7: return std::make_unique<ui::ComboBox>();
    case 8: return std::make_unique<ui::RowComboBox>();
    case 9: return std::make_unique<ui::HeaderButtonGroup>();
    case 10: return std::make_unique<ui::NavigationButtons>();
    case 11: return std::make_unique<ui::StyledLabel>(str(text));
    default: return nullptr;
    }
}

std::unique_ptr<View> make_scroll_bar(int32_t orientation)
{
    return std::make_unique<ui::ScrollBar>(static_cast<ui::ScrollBar::Orientation>(orientation));
}

std::unique_ptr<View> make_round_image_button(rust::Str icon, double size)
{
    return std::make_unique<ui::RoundImageButton>(str(icon), size);
}

std::unique_ptr<View> make_header_button(rust::Str artwork, double size)
{
    return std::make_unique<ui::HeaderButton>(str(artwork), size);
}

std::unique_ptr<View> make_segmented(rust::Vec<rust::String> items, int32_t style)
{
    return std::make_unique<ui::SegmentedControl>(strings(items),
                                                  static_cast<ui::SegmentedControl::Style>(style));
}

// ---- Label ----

void label_set_font_features(View& view, rust::Vec<rust::String> names, rust::Vec<int32_t> values)
{
    NON(Label)
    {
        std::vector<std::pair<std::string, int>> features;
        for (size_t i = 0; i < names.size() && i < values.size(); ++i)
            features.emplace_back(std::string(names[i]), values[i]);
        self->setFontFeatures(std::move(features));
    }
}
void label_set_font_family(View& view, rust::Str family) { NON(Label) self->setFontFamily(str(family)); }
void label_set_color(View& view, bool has, uint32_t argb) { NON(Label) self->setColor(recipe(has, argb)); }
void label_set_fades_when_disabled(View& view, bool v) { NON(Label) self->setFadesWhenDisabled(v); }
void label_set_subpixel(View& view, bool v) { NON(Label) self->setSubpixelAntialiasing(v); }
void label_set_letter_spacing(View& view, double v) { NON(Label) self->setLetterSpacing(v); }
void label_set_wrap(View& view, bool v) { NON(Label) self->setWrap(v); }
void label_set_wrap_anywhere(View& view, bool v) { NON(Label) self->setWrapAnywhere(v); }
void label_set_fixed_line_height(View& view, double v) { NON(Label) self->setFixedLineHeight(v); }
void label_set_elide(View& view, int32_t v) { NON(Label) self->setElide(static_cast<ui::Label::Elide>(v)); }
void label_set_max_lines(View& view, int32_t v) { NON(Label) self->setMaximumLineCount(v); }
void label_set_alignment(View& view, int32_t v)
{
    NON(Label) self->setTextAlignment(static_cast<ui::Label::TextAlignment>(v));
}
void label_set_vertically_centered(View& view, bool v) { NON(Label) self->setVerticallyCentered(v); }
void label_set_spans(View& view, rust::Vec<SpanData> spans)
{
    NON(Label)
    {
        std::vector<ui::Label::Span> list;
        for (const auto& s : spans) {
            ui::Label::Span span;
            span.text = std::string(s.text);
            span.weight = s.weight;
            span.color = recipe(s.has_color, s.color);
            span.italic = s.italic;
            span.underline = s.underline;
            span.link = std::string(s.link);
            list.push_back(std::move(span));
        }
        self->setSpans(std::move(list));
    }
}
rust::String label_text(const View& view) { CON(Label) return rs(self->text()); return {}; }
size_t label_line_count(const View& view) { CON(Label) return self->lineCount(); return 0; }
rust::Vec<double> label_line_geometry(const View& view, size_t line)
{
    rust::Vec<double> out;
    CON(Label)
    {
        if (auto g = self->lineGeometry(line)) {
            out.push_back(g->width);
            out.push_back(g->top);
            out.push_back(g->baseline);
            out.push_back(g->height);
        }
    }
    return out;
}
rust::String label_link_at(const View& view, double x, double y)
{
    CON(Label) return rs(self->linkAt({x, y}));
    return {};
}
bool label_is_elided(const View& view) { CON(Label) return self->isElided(); return false; }
rust::String label_shown_text(const View& view) { CON(Label) return rs(self->shownText()); return {}; }
double label_baseline_offset(const View& view) { CON(Label) return self->baselineOffset(); return 0; }
void styled_label_set_style(View& view, int32_t style, uint32_t argb)
{
    NON(StyledLabel) self->setStyle(static_cast<ui::StyledLabel::Style>(style), ui::Color::fromArgb(argb));
}
int32_t styled_label_style(const View& view)
{
    CON(StyledLabel) return static_cast<int32_t>(self->style());
    return 0;
}

// ---- TextField ----

rust::String field_text(const View& view) { CON(TextField) return rs(self->text()); return {}; }
void field_set_text(View& view, rust::Str v) { NON(TextField) self->setText(str(v)); }
void field_set_placeholder(View& view, rust::Str v) { NON(TextField) self->setPlaceholder(str(v)); }
void field_set_echo_mode(View& view, int32_t v)
{
    NON(TextField) self->setEchoMode(static_cast<ui::TextField::EchoMode>(v));
}
int32_t field_echo_mode(const View& view)
{
    CON(TextField) return static_cast<int32_t>(self->echoMode());
    return 0;
}
void field_set_read_only(View& view, bool v) { NON(TextField) self->setReadOnly(v); }
bool field_is_read_only(const View& view) { CON(TextField) return self->isReadOnly(); return false; }
void field_set_input_purpose(View& view, int32_t v)
{
    NON(TextField) self->setInputPurpose(static_cast<ui::TextPurpose>(v));
}
void field_set_input_hints(View& view, uint32_t v) { NON(TextField) self->setInputHints(v); }
void field_set_max_length(View& view, size_t v) { NON(TextField) self->setMaximumLength(v); }
void field_set_validator(View& view, rust::Box<StrPred> cb)
{
    NON(TextField)
    {
        auto shared = std::make_shared<rust::Box<StrPred>>(std::move(cb));
        self->setValidator([shared](const std::string& text) {
            return call_str_pred(**shared, rust::Str(text.data(), text.size()));
        });
    }
}
void field_set_font_size(View& view, double v) { NON(TextField) self->setFontSize(v); }
void field_set_font_weight(View& view, int32_t v) { NON(TextField) self->setFontWeight(v); }
void field_set_font_family(View& view, rust::Str v) { NON(TextField) self->setFontFamily(str(v)); }
void field_set_centered(View& view, bool v) { NON(TextField) self->setHorizontallyCentered(v); }
void field_set_right_aligned(View& view, bool v) { NON(TextField) self->setRightAligned(v); }
void field_set_text_margins(View& view, double l, double r) { NON(TextField) self->setTextMargins(l, r); }
void field_set_frame_visible(View& view, bool v) { NON(TextField) self->setFrameVisible(v); }
void field_set_fades_when_disabled(View& view, bool v) { NON(TextField) self->setFadesWhenDisabled(v); }
void field_set_text_color(View& view, bool has, uint32_t argb) { NON(TextField) self->setTextColor(recipe(has, argb)); }
void field_set_placeholder_color(View& view, bool has, uint32_t argb)
{
    NON(TextField) self->setPlaceholderColor(recipe(has, argb));
}
void field_set_selection_colors(View& view, bool has_bg, uint32_t bg, bool has_text, uint32_t text)
{
    NON(TextField) self->setSelectionColors(recipe(has_bg, bg), recipe(has_text, text));
}
void field_set_password_character(View& view, rust::Str v) { NON(TextField) self->setPasswordCharacter(str(v)); }
void field_set_caret_width(View& view, double v) { NON(TextField) self->setCaretWidth(v); }
void field_set_cursor_flash_time(View& view, int32_t v) { NON(TextField) self->setCursorFlashTime(v); }
void field_set_select_by_mouse(View& view, bool v) { NON(TextField) self->setSelectByMouse(v); }
void field_set_clipboard_enabled(View& view, bool v) { NON(TextField) self->setClipboardEnabled(v); }
void field_set_context_menu_enabled(View& view, bool v) { NON(TextField) self->setContextMenuEnabled(v); }
void field_clear(View& view) { NON(TextField) self->clear(); }
size_t field_cursor(const View& view) { CON(TextField) return self->cursorPosition(); return 0; }
void field_set_cursor(View& view, size_t v) { NON(TextField) self->setCursorPosition(v); }
void field_select(View& view, size_t a, size_t c) { NON(TextField) self->select(a, c); }
void field_select_all(View& view) { NON(TextField) self->selectAll(); }
bool field_has_selection(const View& view) { CON(TextField) return self->hasSelection(); return false; }
rust::String field_selected_text(const View& view) { CON(TextField) return rs(self->selectedText()); return {}; }
rust::String field_preedit(const View& view) { CON(TextField) return rs(self->preedit()); return {}; }
void field_edit_action(View& view, int32_t action)
{
    NON(TextField)
    {
        switch (action) {
        case 0: self->cut(); break;
        case 1: self->copy(); break;
        case 2: self->paste(); break;
        case 3: self->undo(); break;
        case 4: self->redo(); break;
        }
    }
}
double field_baseline(const View& view) { CON(TextField) return self->baseline(); return 0; }
void field_on_text_changed(View& view, rust::Box<UnitCb> cb) { NON(TextField) self->onTextChanged = unit(std::move(cb)); }
void field_on_text_edited(View& view, rust::Box<UnitCb> cb) { NON(TextField) self->onTextEdited = unit(std::move(cb)); }
void field_on_accepted(View& view, rust::Box<UnitCb> cb) { NON(TextField) self->onAccepted = unit(std::move(cb)); }
void field_on_editing_finished(View& view, rust::Box<UnitCb> cb)
{
    NON(TextField) self->onEditingFinished = unit(std::move(cb));
}
void search_set_fill(View& view, bool has, uint32_t argb) { NON(SearchField) self->setFill(recipe(has, argb)); }
void search_set_icon_metrics(View& view, double a, double b, double c) { NON(SearchField) self->setIconMetrics(a, b, c); }
void search_set_glyph_color(View& view, bool has, uint32_t argb)
{
    NON(SearchField) self->setGlyphColor(recipe(has, argb));
}

// ---- TextArea ----

rust::String area_text(const View& view) { CON(TextArea) return rs(self->text()); return {}; }
void area_set_text(View& view, rust::Str v) { NON(TextArea) self->setText(str(v)); }
void area_set_placeholder(View& view, rust::Str v) { NON(TextArea) self->setPlaceholder(str(v)); }
void area_set_read_only(View& view, bool v) { NON(TextArea) self->setReadOnly(v); }
bool area_is_read_only(const View& view) { CON(TextArea) return self->isReadOnly(); return false; }
void area_set_wrap_mode(View& view, int32_t v) { NON(TextArea) self->setWrapMode(static_cast<ui::TextArea::WrapMode>(v)); }
void area_set_padding(View& view, double l, double t, double r, double b) { NON(TextArea) self->setPadding({l, t, r, b}); }
void area_set_frame_visible(View& view, bool v) { NON(TextArea) self->setFrameVisible(v); }
void area_set_font_size(View& view, double v) { NON(TextArea) self->setFontSize(v); }
void area_set_font(View& view, rust::Str family, double size, int32_t weight)
{
    NON(TextArea) self->setFont(str(family), size, weight);
}
void area_set_alignment(View& view, int32_t v)
{
    NON(TextArea) self->setHorizontalAlignment(static_cast<ui::TextArea::HorizontalAlignment>(v));
}
void area_set_vertically_centered(View& view, bool v) { NON(TextArea) self->setVerticallyCentered(v); }
void area_set_text_color(View& view, bool has, uint32_t argb) { NON(TextArea) self->setTextColor(color(has, argb)); }
void area_set_selection_colors(View& view, bool has_bg, uint32_t bg, bool has_text, uint32_t text)
{
    NON(TextArea) self->setSelectionColors(color(has_bg, bg), color(has_text, text));
}
void area_set_persistent_selection(View& view, bool v) { NON(TextArea) self->setPersistentSelection(v); }
size_t area_cursor(const View& view) { CON(TextArea) return self->cursorPosition(); return 0; }
void area_set_cursor(View& view, size_t v) { NON(TextArea) self->setCursorPosition(v); }
void area_select(View& view, size_t a, size_t c) { NON(TextArea) self->select(a, c); }
void area_select_all(View& view) { NON(TextArea) self->selectAll(); }
bool area_has_selection(const View& view) { CON(TextArea) return self->hasSelection(); return false; }
rust::String area_selected_text(const View& view) { CON(TextArea) return rs(self->selectedText()); return {}; }
rust::String area_preedit(const View& view) { CON(TextArea) return rs(self->preedit()); return {}; }
void area_edit_action(View& view, int32_t action)
{
    NON(TextArea)
    {
        switch (action) {
        case 0: self->cut(); break;
        case 1: self->copy(); break;
        case 2: self->paste(); break;
        case 3: self->undo(); break;
        case 4: self->redo(); break;
        }
    }
}
double area_height_for_width(const View& view, double width)
{
    CON(TextArea) return self->heightForWidth(width);
    return 0;
}
void area_on_text_changed(View& view, rust::Box<UnitCb> cb) { NON(TextArea) self->onTextChanged = unit(std::move(cb)); }

// ---- toggles ----

void toggle_set_text(View& view, rust::Str v) { NON(ToggleControl) self->setText(str(v)); }
rust::String toggle_text(const View& view) { CON(ToggleControl) return rs(self->text()); return {}; }
void toggle_set_padding(View& view, double l, double t, double r, double b) { NON(ToggleControl) self->setPadding({l, t, r, b}); }
bool toggle_is_checked(const View& view) { CON(ToggleControl) return self->isChecked(); return false; }
void toggle_set_checked(View& view, bool v) { NON(ToggleControl) self->setChecked(v); }
void toggle_on_toggled(View& view, rust::Box<BoolCb> cb) { NON(ToggleControl) self->onToggled = boolean(std::move(cb)); }

// ---- RadioGroup ----

std::unique_ptr<ButtonGroup> group_new() { return std::make_unique<ButtonGroup>(); }
void group_add(ButtonGroup& group, View& view) { NON(RadioButton) group.add(self); }
void group_remove(ButtonGroup& group, View& view) { NON(RadioButton) group.remove(self); }
int32_t group_checked_index(const ButtonGroup& group) { return group.checkedIndex(); }
void group_on_changed(ButtonGroup& group, rust::Box<IntCb> cb) { group.onChanged = integer(std::move(cb)); }

// ---- Slider ----

void slider_set_range(View& view, double a, double b) { NON(Slider) self->setRange(a, b); }
void slider_set_step(View& view, double v) { NON(Slider) self->setStepSize(v); }
void slider_set_stepped(View& view, bool v) { NON(Slider) self->setStepped(v); }
void slider_set_snap_mode(View& view, int32_t v) { NON(Slider) self->setSnapMode(static_cast<ui::Slider::SnapMode>(v)); }
double slider_value(const View& view) { CON(Slider) return self->value(); return 0; }
void slider_set_value(View& view, double v) { NON(Slider) self->setValue(v); }
void slider_set_value_tool_tip(View& view, rust::Box<ValueText> cb)
{
    NON(Slider)
    {
        auto shared = std::make_shared<rust::Box<ValueText>>(std::move(cb));
        self->setValueToolTip([shared](double value) { return std::string(call_value_text(**shared, value)); });
    }
}
bool slider_is_pressed(const View& view) { CON(Slider) return self->isPressed(); return false; }
void slider_on_moved(View& view, rust::Box<F64Cb> cb) { NON(Slider) self->onMoved = number(std::move(cb)); }
void slider_on_pressed_changed(View& view, rust::Box<UnitCb> cb)
{
    NON(Slider) self->onPressedChanged = unit(std::move(cb));
}

// ---- SegmentedControl ----

void seg_set_items(View& view, rust::Vec<rust::String> v) { NON(SegmentedControl) self->setItems(strings(v)); }
size_t seg_count(const View& view) { CON(SegmentedControl) return self->count(); return 0; }
int32_t seg_current(const View& view) { CON(SegmentedControl) return self->currentIndex(); return -1; }
void seg_set_current(View& view, int32_t i, bool animated) { NON(SegmentedControl) self->setCurrentIndex(i, animated); }
bool seg_is_gliding(const View& view) { CON(SegmentedControl) return self->isGliding(); return false; }
rust::Vec<double> seg_plate_rect(const View& view)
{
    rust::Vec<double> out;
    CON(SegmentedControl)
    {
        auto r = self->plateRect();
        out.push_back(r.x);
        out.push_back(r.y);
        out.push_back(r.width);
        out.push_back(r.height);
    }
    return out;
}
void seg_set_content_height(View& view, double v) { NON(SegmentedControl) self->setContentHeight(v); }
void seg_set_plate_inset(View& view, double v) { NON(SegmentedControl) self->setPlateInset(v); }
void seg_set_font_size(View& view, double v) { NON(SegmentedControl) self->setFontSize(v); }
void seg_set_track_color(View& view, bool has, uint32_t argb) { NON(SegmentedControl) self->setTrackColor(recipe(has, argb)); }
double seg_padding(const View& view) { CON(SegmentedControl) return self->padding(); return 0; }
double seg_implicit_item_width(const View& view, size_t i) { CON(SegmentedControl) return self->implicitItemWidth(i); return 0; }
void seg_on_current_changed(View& view, rust::Box<IntCb> cb) { NON(SegmentedControl) self->onCurrentChanged = integer(std::move(cb)); }

// ---- ComboBox ----

void combo_set_items(View& view, rust::Vec<rust::String> v) { NON(ComboBox) self->setItems(strings(v)); }
rust::Vec<rust::String> combo_items(const View& view)
{
    CON(ComboBox) return rust_strings(self->items());
    return {};
}
int32_t combo_current(const View& view) { CON(ComboBox) return self->currentIndex(); return -1; }
void combo_set_current(View& view, int32_t i) { NON(ComboBox) self->setCurrentIndex(i); }
rust::String combo_current_text(const View& view) { CON(ComboBox) return rs(self->currentText()); return {}; }
void combo_set_item_icons(View& view, rust::Vec<rust::String> v) { NON(ComboBox) self->setItemIcons(strings(v)); }
void combo_set_font_preview(View& view, bool v) { NON(ComboBox) self->setFontPreview(v); }
bool combo_is_menu_open(const View& view) { CON(ComboBox) return self->isMenuOpen(); return false; }
void combo_set_editable(View& view, bool v) { NON(ComboBox) self->setEditable(v); }
bool combo_is_editable(const View& view) { CON(ComboBox) return self->isEditable(); return false; }
rust::String combo_edit_text(const View& view) { CON(ComboBox) return rs(self->editText()); return {}; }
void combo_set_edit_text(View& view, rust::Str v) { NON(ComboBox) self->setEditText(str(v)); }
View* combo_field(View& view) { NON(ComboBox) return self->field(); return nullptr; }
void combo_on_activated(View& view, rust::Box<IntCb> cb) { NON(ComboBox) self->onActivated = integer(std::move(cb)); }
void combo_on_accepted(View& view, rust::Box<UnitCb> cb) { NON(ComboBox) self->onAccepted = unit(std::move(cb)); }
void combo_on_edit_text_changed(View& view, rust::Box<UnitCb> cb) { NON(ComboBox) self->onEditTextChanged = unit(std::move(cb)); }
void combo_on_focus_lost(View& view, rust::Box<UnitCb> cb) { NON(ComboBox) self->onFocusLost = unit(std::move(cb)); }

// ---- RowComboBox ----

void row_combo_set_items(View& view, rust::Vec<rust::String> texts, rust::Vec<rust::String> icons)
{
    NON(RowComboBox)
    {
        std::vector<ui::RowComboBox::Item> items;
        for (size_t i = 0; i < texts.size(); ++i)
            items.push_back({std::string(texts[i]), i < icons.size() ? std::string(icons[i]) : std::string()});
        self->setItems(std::move(items));
    }
}
int32_t row_combo_count(const View& view) { CON(RowComboBox) return self->count(); return 0; }
int32_t row_combo_current(const View& view) { CON(RowComboBox) return self->currentIndex(); return -1; }
void row_combo_set_current(View& view, int32_t i) { NON(RowComboBox) self->setCurrentIndex(i); }
rust::String row_combo_current_text(const View& view) { CON(RowComboBox) return rs(self->currentText()); return {}; }
void row_combo_set_display_text(View& view, bool has, rust::Str text)
{
    NON(RowComboBox) self->setDisplayText(has ? std::optional<std::string>(str(text)) : std::nullopt);
}
void row_combo_set_font_preview(View& view, bool v) { NON(RowComboBox) self->setFontPreview(v); }
double row_combo_trailing_overhang(const View& view) { CON(RowComboBox) return self->trailingOverhang(); return 0; }
void row_combo_on_activated(View& view, rust::Box<IntCb> cb) { NON(RowComboBox) self->onActivated = integer(std::move(cb)); }

// ---- ScrollBar ----

void scrollbar_set_range(View& view, double a, double b, double c) { NON(ScrollBar) self->setRange(a, b, c); }
void scrollbar_set_moving(View& view, bool v) { NON(ScrollBar) self->setMoving(v); }
void scrollbar_set_always_shown(View& view, bool v) { NON(ScrollBar) self->setAlwaysShown(v); }
void scrollbar_set_padding(View& view, double a, double b) { NON(ScrollBar) self->setPadding(a, b); }
bool scrollbar_is_needed(const View& view) { CON(ScrollBar) return self->isNeeded(); return false; }
void scrollbar_set_dark_mode(View& view, int32_t mode)
{
    NON(ScrollBar) self->setDarkMode(mode < 0 ? std::nullopt : std::optional<bool>(mode != 0));
}
void scrollbar_on_position_requested(View& view, rust::Box<F64Cb> cb)
{
    NON(ScrollBar) self->onPositionRequested = number(std::move(cb));
}

// ---- RoundImageButton ----

void rib_set_button_size(View& view, double v) { NON(RoundImageButton) self->setButtonSize(v); }
double rib_button_size(const View& view) { CON(RoundImageButton) return self->buttonSize(); return 0; }
void rib_set_icon_margins(View& view, double v) { NON(RoundImageButton) self->setIconMargins(v); }
void rib_set_icon_size(View& view, double v) { NON(RoundImageButton) self->setIconSize(v); }
double rib_icon_size(const View& view) { CON(RoundImageButton) return self->iconSize(); return 0; }
void rib_set_icon_offset(View& view, double x, double y) { NON(RoundImageButton) self->setIconOffset({x, y}); }
void rib_set_icon_name(View& view, rust::Str v) { NON(RoundImageButton) self->setIconName(str(v)); }
rust::String rib_icon_name(const View& view) { CON(RoundImageButton) return rs(self->iconName()); return {}; }
void rib_set_source(View& view, rust::Str v) { NON(RoundImageButton) self->setSource(str(v)); }
rust::String rib_source(const View& view) { CON(RoundImageButton) return rs(self->source()); return {}; }
void rib_set_icon_color(View& view, bool has, uint32_t argb) { NON(RoundImageButton) self->setIconColor(color(has, argb)); }
void rib_set_background_color(View& view, bool has, uint32_t argb) { NON(RoundImageButton) self->setBackgroundColor(color(has, argb)); }
void rib_set_hovered_color(View& view, bool has, uint32_t argb) { NON(RoundImageButton) self->setHoveredColor(color(has, argb)); }
void rib_set_pressed_color(View& view, bool has, uint32_t argb) { NON(RoundImageButton) self->setPressedColor(color(has, argb)); }
void rib_set_highlighted(View& view, bool v) { NON(RoundImageButton) self->setHighlighted(v); }
bool rib_is_highlighted(const View& view) { CON(RoundImageButton) return self->isHighlighted(); return false; }
void rib_set_checked(View& view, bool v) { NON(RoundImageButton) self->setChecked(v); }
bool rib_is_checked(const View& view) { CON(RoundImageButton) return self->isChecked(); return false; }
void rib_set_icon_opacity(View& view, bool has, double v)
{
    NON(RoundImageButton) self->setIconOpacity(has ? std::optional<double>(v) : std::nullopt);
}
bool rib_is_pressed(const View& view) { CON(RoundImageButton) return self->isPressed(); return false; }
void rib_on_clicked(View& view, rust::Box<UnitCb> cb) { NON(RoundImageButton) self->onClicked = unit(std::move(cb)); }

// ---- HeaderButton and groups ----

void hb_set_artwork(View& view, rust::Str v) { NON(HeaderButton) self->setArtwork(str(v)); }
rust::String hb_artwork(const View& view) { CON(HeaderButton) return rs(self->artwork()); return {}; }
void hb_set_glyph(View& view, rust::Str name, double size) { NON(HeaderButton) self->setGlyph(str(name), size); }
void hb_set_checked(View& view, bool v) { NON(HeaderButton) self->setChecked(v); }
bool hb_is_checked(const View& view) { CON(HeaderButton) return self->isChecked(); return false; }
void hb_set_highlighted(View& view, bool v) { NON(HeaderButton) self->setHighlighted(v); }
void hb_set_plate_alphas(View& view, double lh, double lp, double dh, double dp)
{
    NON(HeaderButton) self->setPlateAlphas({lh, lp}, {dh, dp});
}
void hb_set_glyph_color(View& view, bool has, uint32_t argb) { NON(HeaderButton) self->setGlyphColor(color(has, argb)); }
void hb_set_window_control(View& view, bool v) { NON(HeaderButton) self->setWindowControl(v); }
void hb_set_group_hovered(View& view, bool v) { NON(HeaderButton) self->setGroupHovered(v); }
void hb_set_segment(View& view, bool v) { NON(HeaderButton) self->setSegment(v); }
void hb_on_clicked(View& view, rust::Box<UnitCb> cb) { NON(HeaderButton) self->onClicked = unit(std::move(cb)); }
View* hbg_add_button(View& view, rust::Str glyph, double size)
{
    NON(HeaderButtonGroup) return self->addButton(str(glyph), size);
    return nullptr;
}
size_t hbg_count(const View& view) { CON(HeaderButtonGroup) return self->buttons().size(); return 0; }
View* hbg_button(View& view, size_t index)
{
    NON(HeaderButtonGroup) return index < self->buttons().size() ? self->buttons()[index] : nullptr;
    return nullptr;
}
View* nav_back(View& view) { NON(NavigationButtons) return self->back(); return nullptr; }
View* nav_forward(View& view) { NON(NavigationButtons) return self->forward(); return nullptr; }

} // namespace cutefish_rs_controls
