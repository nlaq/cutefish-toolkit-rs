#include "cutefish-toolkit/src/custom.rs.h"

#include <functional>
#include <string>

namespace cutefish_rs_custom {

namespace ui = cutefish::ui;

namespace {

PointerData pointer_data(const ui::PointerEvent& e)
{
    PointerData d;
    d.x = e.position.x;
    d.y = e.position.y;
    d.device = static_cast<int32_t>(e.device);
    d.button = static_cast<int32_t>(e.button);
    d.modifiers = e.modifiers;
    d.click_count = e.clickCount;
    return d;
}

KeyData key_data(const ui::KeyEvent& e)
{
    KeyData d;
    d.key = e.key;
    d.keycode = e.keycode;
    d.text = rust::String(e.text);
    d.modifiers = e.modifiers;
    d.repeat = e.repeat;
    return d;
}

DragData drag_data(const ui::DragEvent& e)
{
    DragData d;
    d.x = e.position.x;
    d.y = e.position.y;
    d.modifiers = e.modifiers;
    return d;
}

class RustView : public ui::View
{
public:
    explicit RustView(rust::Box<ViewImpl> impl)
        : m_impl(std::move(impl))
    {
    }

    bool m_pointer = false;
    bool m_focus = false;
    bool m_textInput = false;

    ui::SizeF sizeHint() const override
    {
        auto v = view_size_hint(*m_impl);
        return v.size() >= 2 ? ui::SizeF{v[0], v[1]} : ui::SizeF{};
    }
    double heightForWidth(double width) const override
    {
        auto v = view_height_for_width(*m_impl, width);
        return v.empty() ? sizeHint().height : v[0];
    }
    ui::RectF visualRect() const override
    {
        auto v = view_visual_rect(*m_impl);
        return v.size() >= 4 ? ui::RectF{v[0], v[1], v[2], v[3]} : localRect();
    }
    bool acceptsPointer() const override { return m_pointer; }
    bool acceptsFocus() const override { return m_focus; }

protected:
    void pointerEnter() override { view_pointer_enter(*m_impl); }
    void pointerLeave() override { view_pointer_leave(*m_impl); }
    void pointerPress(const ui::PointerEvent& e) override { view_pointer_press(*m_impl, pointer_data(e)); }
    void pointerMove(const ui::PointerEvent& e) override { view_pointer_move(*m_impl, pointer_data(e)); }
    void pointerRelease(const ui::PointerEvent& e) override { view_pointer_release(*m_impl, pointer_data(e)); }
    void hoverChanged() override { view_hover_changed(*m_impl); }
    void hoverMove(const ui::PointerEvent& e) override { view_hover_move(*m_impl, pointer_data(e)); }
    void enabledChanged() override { view_enabled_changed(*m_impl); }
    void focusIn(ui::FocusReason r) override { view_focus_in(*m_impl, static_cast<int32_t>(r)); }
    void focusOut() override { view_focus_out(*m_impl); }
    bool keyPress(const ui::KeyEvent& e) override { return view_key_press(*m_impl, key_data(e)); }
    bool keyRelease(const ui::KeyEvent& e) override { return view_key_release(*m_impl, key_data(e)); }
    bool scroll(const ui::ScrollEvent& e) override
    {
        ScrollData d;
        d.delta_x = e.deltaX;
        d.delta_y = e.deltaY;
        d.value120_x = e.value120X;
        d.value120_y = e.value120Y;
        d.precise = e.precise;
        d.stop = e.stop;
        d.modifiers = e.modifiers;
        d.time = e.time;
        return view_scroll(*m_impl, d);
    }
    bool acceptsTextInput() const override { return m_textInput; }
    ui::TextInputState textInputState() const override
    {
        TextStateData d = view_text_input_state(*m_impl);
        ui::TextInputState s;
        s.surroundingText = std::string(d.surrounding_text);
        s.cursor = d.cursor;
        s.anchor = d.anchor;
        s.cursorRectangle = ui::RectF{d.rect_x, d.rect_y, d.rect_width, d.rect_height};
        s.purpose = static_cast<ui::TextPurpose>(d.purpose);
        s.hints = d.hints;
        return s;
    }
    void textInput(const ui::TextInputEvent& e) override
    {
        TextEventData d;
        d.delete_before = e.deleteBefore;
        d.delete_after = e.deleteAfter;
        d.commit = rust::String(e.commit);
        d.preedit = rust::String(e.preedit);
        d.preedit_cursor_begin = e.preeditCursorBegin;
        d.preedit_cursor_end = e.preeditCursorEnd;
        view_text_input(*m_impl, d);
    }
    bool canDrop(const ui::DropOffer& offer) const override
    {
        return view_can_drop(*m_impl, offer);
    }
    void dragEnter(const ui::DragEvent& e) override
    {
        if (e.offer)
            view_drag_enter(*m_impl, drag_data(e), *e.offer);
    }
    uint32_t dragUpdate(const ui::DragEvent& e) override
    {
        return e.offer ? view_drag_update(*m_impl, drag_data(e), *e.offer) : 0;
    }
    void dragLeave() override { view_drag_leave(*m_impl); }
    uint32_t drop(const ui::DragEvent& e) override
    {
        return e.offer ? view_drop(*m_impl, drag_data(e), *e.offer) : 0;
    }
    bool gesture(const ui::GestureEvent& e) override
    {
        GestureData d;
        d.kind = static_cast<int32_t>(e.type);
        d.fingers = e.fingers;
        d.delta_x = e.delta.x;
        d.delta_y = e.delta.y;
        d.scale = e.scale;
        d.rotation = e.rotation;
        d.cancelled = e.cancelled;
        d.modifiers = e.modifiers;
        d.time = e.time;
        return view_gesture(*m_impl, d);
    }
    void layout() override { view_layout(*m_impl); }
    void childrenLaidOut() override { view_children_laid_out(*m_impl); }
    void paint(ui::Painter& painter) override { view_paint(*m_impl, painter); }

private:
    mutable rust::Box<ViewImpl> m_impl;
};

} // namespace

std::unique_ptr<View> make_custom_view(rust::Box<ViewImpl> impl) { return std::make_unique<RustView>(std::move(impl)); }
void custom_set_accepts_pointer(View& v, bool b)
{
    if (auto* self = dynamic_cast<RustView*>(&v))
        self->m_pointer = b;
}
void custom_set_accepts_focus(View& v, bool b)
{
    if (auto* self = dynamic_cast<RustView*>(&v))
        self->m_focus = b;
}
void custom_set_accepts_text_input(View& v, bool b)
{
    if (auto* self = dynamic_cast<RustView*>(&v))
        self->m_textInput = b;
}

void custom_update_text_input(View& v) { v.updateTextInput(); }

rust::Vec<rust::String> offer_mime_types(const DropOffer& o)
{
    rust::Vec<rust::String> out;
    for (const auto& t : o.mimeTypes())
        out.push_back(rust::String(t));
    return out;
}
uint32_t offer_source_actions(const DropOffer& o) { return o.sourceActions(); }
uint32_t offer_action(const DropOffer& o) { return o.action(); }
void offer_read(const DropOffer& offer, rust::Str mime_type, rust::Box<DropDataCb> done)
{
    auto shared = std::make_shared<rust::Box<DropDataCb>>(std::move(done));
    const_cast<DropOffer&>(offer).read(std::string(mime_type.data(), mime_type.size()), [shared](std::string data) {
        rust::Vec<uint8_t> bytes;
        for (unsigned char c : data)
            bytes.push_back(c);
        call_drop_data(**shared, std::move(bytes));
    });
}

} // namespace cutefish_rs_custom
