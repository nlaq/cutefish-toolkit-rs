#pragma once

#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/view.h"
#include "ui/window.h"

namespace cutefish_rs_effects {

using cutefish::ui::View;
using cutefish::ui::Window;

// Window background: blur, glass, subsurface blur, translucency.
void window_set_background_blur(Window& window, double x, double y, double w, double h, double radius);
void window_clear_background_blur(Window& window);
void window_set_background_glass(Window& window, rust::Slice<const double> material);
void window_clear_background_glass(Window& window);
bool window_background_glass_available(const Window& window);
void window_set_subsurface_blur(Window& window, double x, double y, double w, double h, double radius);
void window_clear_subsurface_blur(Window& window);
void window_set_subsurface_blur_fill(Window& window, rust::Slice<const double> tint,
                                     int32_t blend, rust::Slice<const double> color);
void window_set_background_color(Window& window, uint32_t argb);
void window_unset_background_color(Window& window);
void window_set_translucent_subpixel_text(Window& window, bool subpixel);

// A layered view's backdrop: areas are x, y, w, h, radius repeated.
void view_set_backdrop(View& view, rust::Slice<const double> areas, double blur, double saturation);
void view_clear_backdrop(View& view);

void view_set_layered(View& view, bool layered);

// Tool tips.
void view_set_tool_tip(View& view, rust::Str text);
rust::String view_tool_tip(const View& view);
void window_pin_tool_tip(Window& window, View& view, double x, double y, double w, double h,
                         rust::Str text);
void window_unpin_tool_tip(Window& window, View& view);

} // namespace cutefish_rs_effects
