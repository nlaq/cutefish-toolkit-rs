#include "cutefish-toolkit/src/effects_shim.h"

#include <optional>
#include <string>

namespace cutefish_rs_effects {

namespace ui = cutefish::ui;

namespace {
std::string str(rust::Str s) { return std::string(s.data(), s.size()); }
} // namespace

void window_set_background_blur(Window& window, double x, double y, double w, double h, double radius)
{
    window.setBackgroundBlur({x, y, w, h}, radius);
}

void window_clear_background_blur(Window& window) { window.setBackgroundBlur({0, 0, 0, 0}, 0); }

// The slice holds the 19 fields of GlassMaterial in declaration order.
void window_set_background_glass(Window& window, rust::Slice<const double> m)
{
    if (m.size() < 19)
        return;
    ui::GlassMaterial g;
    g.blurSigma = m[0];
    g.bevel = m[1];
    g.depth = m[2];
    g.ior = m[3];
    g.profile = m[4];
    g.displacement = m[5];
    g.chroma = m[6];
    g.lightAngle = m[7];
    g.specularIntensity = m[8];
    g.shininess = m[9];
    g.sheen = m[10];
    g.ambientOcclusion = m[11];
    g.ambientOcclusionRadius = m[12];
    g.saturation = m[13];
    g.tintRed = m[14];
    g.tintGreen = m[15];
    g.tintBlue = m[16];
    g.tintAlpha = m[17];
    g.rim = m[18];
    window.setBackgroundGlass(g);
}

void window_clear_background_glass(Window& window) { window.setBackgroundGlass(std::nullopt); }

bool window_background_glass_available(const Window& window)
{
    return window.backgroundGlassAvailable();
}

void window_set_subsurface_blur(Window& window, double x, double y, double w, double h, double radius)
{
    window.setSubsurfaceBlur({x, y, w, h}, radius);
}

void window_clear_subsurface_blur(Window& window) { window.setSubsurfaceBlur({0, 0, 0, 0}, 0); }

void window_set_subsurface_blur_fill(Window& window, rust::Slice<const double> tint, int32_t blend,
                                     rust::Slice<const double> color)
{
    if (tint.size() < 4 || color.size() < 4)
        return;
    ui::BackdropFill fill;
    for (int i = 0; i < 4; ++i) {
        fill.tint[i] = tint[i];
        fill.color[i] = color[i];
    }
    fill.blend = static_cast<ui::BackdropFill::Blend>(blend);
    window.setSubsurfaceBlurFill(fill);
}

void window_set_background_color(Window& window, uint32_t argb)
{
    window.setBackgroundColor(ui::ColorRecipe(ui::Color::fromArgb(argb)));
}

void window_unset_background_color(Window& window) { window.setBackgroundColor(std::nullopt); }

void window_set_translucent_subpixel_text(Window& window, bool subpixel)
{
    window.setTranslucentSubpixelText(subpixel);
}

void view_set_backdrop(View& view, rust::Slice<const double> areas, double blur, double saturation)
{
    std::vector<View::BackdropArea> list;
    for (size_t i = 0; i + 4 < areas.size(); i += 5)
        list.push_back({{areas[i], areas[i + 1], areas[i + 2], areas[i + 3]}, areas[i + 4]});
    view.setBackdrop(list, blur, saturation);
}

void view_clear_backdrop(View& view) { view.setBackdrop({}, 0, 1); }

void view_set_layered(View& view, bool layered) { view.setLayered(layered); }

void view_set_tool_tip(View& view, rust::Str text) { view.setToolTip(str(text)); }

rust::String view_tool_tip(const View& view) { return rust::String(view.toolTip()); }

void window_pin_tool_tip(Window& window, View& view, double x, double y, double w, double h,
                         rust::Str text)
{
    window.pinToolTip(&view, {x, y, w, h}, str(text));
}

void window_unpin_tool_tip(Window& window, View& view) { window.unpinToolTip(&view); }

} // namespace cutefish_rs_effects
