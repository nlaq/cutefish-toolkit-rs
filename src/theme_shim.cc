#include "cutefish-toolkit/src/theme.rs.h"

#include <memory>

namespace cutefish_rs_theme {

namespace ui = cutefish::ui;

namespace {

ThemeData to_data(const ui::Theme& t)
{
    ThemeData d;
    d.dark_mode = t.darkMode;
    d.background = t.background.argb();
    d.second_background = t.secondBackground.argb();
    d.alternate_background = t.alternateBackground.argb();
    d.text = t.text.argb();
    d.disabled_text = t.disabledText.argb();
    d.highlight = t.highlight.argb();
    d.highlighted_text = t.highlightedText.argb();
    d.small_radius = t.smallRadius;
    d.medium_radius = t.mediumRadius;
    d.big_radius = t.bigRadius;
    d.huge_radius = t.hugeRadius;
    d.window_radius = t.windowRadius;
    d.small_spacing = t.smallSpacing;
    d.medium_spacing = t.mediumSpacing;
    d.large_spacing = t.largeSpacing;
    d.font_family = rust::String(t.fontFamily);
    d.fixed_font_family = rust::String(t.fixedFontFamily);
    d.font_point_size = t.fontPointSize;
    d.icon_theme = rust::String(t.iconTheme);
    d.continuous_corners = t.continuousCorners;
    d.colored_window_controls = t.coloredWindowControls;
    return d;
}

ui::Theme from_data(const ThemeData& d)
{
    ui::Theme t;
    t.darkMode = d.dark_mode;
    t.background = ui::Color::fromArgb(d.background);
    t.secondBackground = ui::Color::fromArgb(d.second_background);
    t.alternateBackground = ui::Color::fromArgb(d.alternate_background);
    t.text = ui::Color::fromArgb(d.text);
    t.disabledText = ui::Color::fromArgb(d.disabled_text);
    t.highlight = ui::Color::fromArgb(d.highlight);
    t.highlightedText = ui::Color::fromArgb(d.highlighted_text);
    t.smallRadius = d.small_radius;
    t.mediumRadius = d.medium_radius;
    t.bigRadius = d.big_radius;
    t.hugeRadius = d.huge_radius;
    t.windowRadius = d.window_radius;
    t.smallSpacing = d.small_spacing;
    t.mediumSpacing = d.medium_spacing;
    t.largeSpacing = d.large_spacing;
    t.fontFamily = std::string(d.font_family);
    t.fixedFontFamily = std::string(d.fixed_font_family);
    t.fontPointSize = d.font_point_size;
    t.iconTheme = std::string(d.icon_theme);
    t.continuousCorners = d.continuous_corners;
    t.coloredWindowControls = d.colored_window_controls;
    return t;
}

cutefish::base::Subscription g_changed;

} // namespace

ThemeData theme_current() { return to_data(ui::Theme::current()); }
ThemeData theme_light() { return to_data(ui::Theme::light()); }
ThemeData theme_dark() { return to_data(ui::Theme::dark()); }
void theme_set_current(const ThemeData& theme) { ui::Theme::setCurrent(from_data(theme)); }
uint64_t theme_generation() { return ui::Theme::generation(); }
void theme_on_changed(rust::Box<UnitCb> callback)
{
    auto shared = std::make_shared<rust::Box<UnitCb>>(std::move(callback));
    g_changed = ui::Theme::changed().connect([shared] { call_unit(**shared); });
}
uint32_t theme_color(uint16_t id, int32_t mode)
{
    const ui::ColorProvider& provider = mode < 0 ? ui::ColorProvider::current() : ui::ColorProvider::forMode(mode != 0);
    return provider.get(static_cast<ui::ColorId>(id)).argb();
}

} // namespace cutefish_rs_theme
