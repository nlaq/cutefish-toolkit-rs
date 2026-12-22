#pragma once

#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/bitmap.h"
#include "ui/painter.h"
#include "ui/window_controls.h"

namespace cutefish_rs_window_controls {

using cutefish::ui::Bitmap;
using cutefish::ui::Painter;

struct ControlState;

void controls_paint(Painter&, double x, double y, double w, double h, const ControlState& state);
rust::Vec<double> controls_visual_rect(double x, double y, double w, double h, const ControlState& state);
uint32_t controls_ink_color(bool dark, bool strong);
void controls_paint_group_plate(Painter&, double x, double y, double w, double h, bool dark);
std::unique_ptr<Bitmap> controls_render(const ControlState& state, double scale, int32_t format);

} // namespace cutefish_rs_window_controls
