#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/bitmap.h"
#include "ui/font_file.h"
#include "ui/glyph_run.h"
#include "ui/painter.h"
#include "ui/text_layout.h"

namespace cutefish_rs_text {

using cutefish::ui::Bitmap;
using cutefish::ui::FontMetrics;
using cutefish::ui::FontSample;
using cutefish::ui::GlyphRenderer;
using cutefish::ui::Painter;
using cutefish::ui::TextLayout;

struct FontData;
struct FormatData;
struct LineData;
struct ClusterData;
struct FamilyData;
struct FaceData;

// ---- FontMetrics ----
std::unique_ptr<FontMetrics> metrics_new(const FontData& font, double scale, bool hinted);
double metrics_pixel_size(const FontMetrics&);
// ascent, descent, leading, underline position, line width, strike-out position
rust::Vec<double> metrics_values(const FontMetrics&);
double metrics_advance(const FontMetrics&, rust::Str text);
rust::String metrics_family(const FontMetrics&);
bool metrics_fixed_pitch(const FontMetrics&);

// ---- TextLayout ----
std::unique_ptr<TextLayout> layout_new(rust::Str text, const FontData& font, double scale, bool hinted);
void layout_set_text(TextLayout&, rust::Str text);
rust::String layout_text(const TextLayout&);
void layout_set_font(TextLayout&, const FontData& font);
void layout_set_scale(TextLayout&, double scale, bool hinted);
void layout_set_wrap(TextLayout&, int32_t wrap);
void layout_set_tab_stop_distance(TextLayout&, double);
void layout_set_letter_spacing(TextLayout&, double);
void layout_set_formats(TextLayout&, rust::Slice<const FormatData> formats);
void layout_set_default_color(TextLayout&, uint32_t argb);
void layout_set_opaque_color_glyphs(TextLayout&, bool);
void layout_begin(TextLayout&);
int32_t layout_create_line(TextLayout&, double width, double x, double y);
void layout_end(TextLayout&);
int32_t layout_line_count(const TextLayout&);
LineData layout_line_at(const TextLayout&, int32_t index);
int32_t layout_line_for_position(const TextLayout&, size_t offset);
double layout_maximum_width(const TextLayout&);
double layout_cursor_to_x(const TextLayout&, int32_t line, size_t offset);
size_t layout_x_to_cursor(const TextLayout&, int32_t line, double x);
void layout_draw(TextLayout&, Painter&, double x, double y);
FontData system_fixed_font();

// ---- GlyphRenderer ----
std::unique_ptr<GlyphRenderer> glyphs_new(const FontData& font, double scale);
double glyphs_scale(const GlyphRenderer&);
void glyphs_draw(GlyphRenderer&, Painter&, uint32_t argb, double baseline, rust::Slice<const ClusterData> clusters,
                 double stretch_x, double stretch_y, double origin_x, double origin_y);
double glyphs_advance(GlyphRenderer&, rust::Str cluster);
size_t glyphs_cached(const GlyphRenderer&);
void glyphs_clear_cache(GlyphRenderer&);
void fill_device_rect(Painter&, int32_t x, int32_t y, int32_t w, int32_t h, uint32_t argb);
rust::Vec<FamilyData> font_families();

// ---- font files ----
rust::Vec<FaceData> read_font_faces(rust::Str path);
int32_t default_font_face(rust::Slice<const FaceData> faces);
rust::Vec<rust::String> installed_font_files(const FaceData& face);
std::unique_ptr<Bitmap> render_font_glyphs(rust::Str path, int32_t index, rust::Str text, double pixel_size,
                                           uint32_t argb);
std::unique_ptr<FontSample> sample_new(rust::Str path, int32_t index);
bool sample_is_valid(const FontSample&);
rust::Vec<double> sample_measure(const FontSample&, rust::Str text, double size);
void sample_draw(const FontSample&, Painter&, rust::Str text, double size, double x, double y, uint32_t argb);

void set_text_configuration_file(rust::Str path);

} // namespace cutefish_rs_text
