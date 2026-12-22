#include "cutefish-toolkit/src/window_controls.rs.h"

namespace cutefish_rs_window_controls {

namespace ui = cutefish::ui;
namespace wc = cutefish::ui::window_controls;

namespace {

wc::State state(const ControlState& s)
{
    wc::State out;
    out.artwork = std::string(s.artwork);
    out.colored = s.colored;
    out.dark = s.dark;
    out.active = s.active;
    out.enabled = s.enabled;
    out.hovered = s.hovered;
    out.pressed = s.pressed;
    return out;
}

} // namespace

void controls_paint(Painter& p, double x, double y, double w, double h, const ControlState& s)
{
    wc::paint(p, ui::RectF{x, y, w, h}, state(s));
}
rust::Vec<double> controls_visual_rect(double x, double y, double w, double h, const ControlState& s)
{
    ui::RectF r = wc::visualRect(ui::RectF{x, y, w, h}, state(s));
    rust::Vec<double> v;
    for (double d : {r.x, r.y, r.width, r.height})
        v.push_back(d);
    return v;
}
uint32_t controls_ink_color(bool dark, bool strong)
{
    ui::Color c = wc::inkColor(dark, strong);
    return (uint32_t(c.a) << 24) | (uint32_t(c.r) << 16) | (uint32_t(c.g) << 8) | uint32_t(c.b);
}
void controls_paint_group_plate(Painter& p, double x, double y, double w, double h, bool dark)
{
    wc::paintGroupPlate(p, ui::RectF{x, y, w, h}, dark);
}
std::unique_ptr<Bitmap> controls_render(const ControlState& s, double scale, int32_t format)
{
    Bitmap b = wc::render(state(s), scale, static_cast<Bitmap::Format>(format));
    if (b.isNull())
        return nullptr;
    return std::make_unique<Bitmap>(std::move(b));
}

} // namespace cutefish_rs_window_controls
