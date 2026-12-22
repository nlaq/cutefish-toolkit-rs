#pragma once

#include <cstdint>

#include "rust/cxx.h"
#include "ui/color_id.h"
#include "ui/color_provider.h"
#include "ui/theme.h"

namespace cutefish_rs_theme {

struct ThemeData;
struct UnitCb;

ThemeData theme_current();
ThemeData theme_light();
ThemeData theme_dark();
void theme_set_current(const ThemeData& theme);
uint64_t theme_generation();
void theme_on_changed(rust::Box<UnitCb> callback);
// `mode`: -1 the current theme, 0 light, 1 dark. `id` is a `ColorId` value.
uint32_t theme_color(uint16_t id, int32_t mode);

} // namespace cutefish_rs_theme
