#pragma once

#include <memory>

#include "rust/cxx.h"
#include "ui/bubble_shape.h"
#include "ui/path.h"
#include "ui/shortcut_convention.h"

namespace cutefish_rs_bubble {

using cutefish::ui::Path;

struct BubbleData;

rust::Vec<double> bubble_body_rect(const BubbleData&);
bool bubble_arrow_visible(const BubbleData&);
double bubble_minimum_edge_length(const BubbleData&);
std::unique_ptr<Path> bubble_path(const BubbleData&);
bool uses_command_keys();

} // namespace cutefish_rs_bubble
