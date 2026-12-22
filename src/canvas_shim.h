#pragma once

#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/bitmap.h"
#include "ui/canvas_2d.h"
#include "ui/painter.h"
#include "ui/path.h"
#include "ui/text_layout.h"

namespace cutefish_rs_canvas {

using cutefish::ui::Bitmap;
using cutefish::ui::Canvas2D;
using cutefish::ui::DmaBufImage;
using cutefish::ui::Painter;
using cutefish::ui::Path;
using cutefish::ui::RetainedBitmap;
using cutefish::ui::TextLayout;

struct PlaneData;

// ---- RetainedBitmap ----
std::unique_ptr<RetainedBitmap> retained_new(const Bitmap&);
std::unique_ptr<RetainedBitmap> retained_clone(const RetainedBitmap&);
int32_t retained_width(const RetainedBitmap&);
int32_t retained_height(const RetainedBitmap&);
size_t retained_byte_count(const RetainedBitmap&);
void retained_update(RetainedBitmap&, const Bitmap&, int32_t x, int32_t y, int32_t w, int32_t h);

// ---- DmaBufImage ----
std::unique_ptr<DmaBufImage> dmabuf_new(int32_t width, int32_t height, uint32_t fourcc, uint64_t modifier,
                                        rust::Slice<const PlaneData> planes);
std::unique_ptr<DmaBufImage> dmabuf_clone(const DmaBufImage&);
int32_t dmabuf_width(const DmaBufImage&);
int32_t dmabuf_height(const DmaBufImage&);
void dmabuf_set_ready_fence(DmaBufImage&, int32_t fd);

// ---- Canvas2D ----
std::unique_ptr<Canvas2D> canvas_over_painter(Painter&);
std::unique_ptr<Canvas2D> canvas_over_bitmap(Bitmap&);
void canvas_save(Canvas2D&);
void canvas_restore(Canvas2D&);
rust::Vec<double> canvas_transform(const Canvas2D&);
void canvas_set_transform(Canvas2D&, double m11, double m12, double m21, double m22, double dx, double dy);
void canvas_concat(Canvas2D&, double m11, double m12, double m21, double m22, double dx, double dy);
void canvas_translate(Canvas2D&, double dx, double dy);
void canvas_scale(Canvas2D&, double sx, double sy);
void canvas_rotate(Canvas2D&, double radians);
double canvas_device_scale(const Canvas2D&);
void canvas_clip_to_rect(Canvas2D&, double x, double y, double w, double h);
void canvas_clip_to_path(Canvas2D&, const Path&);
void canvas_clip_to_bitmap(Canvas2D&, const Bitmap&, double x, double y, double w, double h, bool mirrored);
void canvas_clip_to_retained(Canvas2D&, const RetainedBitmap&, double x, double y, double w, double h, bool mirrored);
rust::Vec<double> canvas_clip_bounds(const Canvas2D&);
void canvas_set_global_alpha(Canvas2D&, double);
double canvas_global_alpha(const Canvas2D&);
void canvas_set_composite(Canvas2D&, int32_t);
void canvas_set_antialias(Canvas2D&, bool);
void canvas_set_image_smoothing(Canvas2D&, int32_t);
void canvas_set_fill_color(Canvas2D&, double r, double g, double b, double a);
void canvas_set_stroke_color(Canvas2D&, double r, double g, double b, double a);
rust::Vec<double> canvas_fill_color(const Canvas2D&);
rust::Vec<double> canvas_stroke_color(const Canvas2D&);
void canvas_set_line_width(Canvas2D&, double);
double canvas_line_width(const Canvas2D&);
void canvas_set_line_cap(Canvas2D&, int32_t);
void canvas_set_line_join(Canvas2D&, int32_t);
void canvas_set_miter_limit(Canvas2D&, double);
void canvas_set_line_dash(Canvas2D&, rust::Slice<const double> lengths, double offset);
void canvas_set_shadow(Canvas2D&, double dx, double dy, double blur, double r, double g, double b, double a);
void canvas_fill_path(Canvas2D&, const Path&);
void canvas_stroke_path(Canvas2D&, const Path&);
void canvas_fill_rect(Canvas2D&, double x, double y, double w, double h);
void canvas_stroke_rect(Canvas2D&, double x, double y, double w, double h);
void canvas_clear_rect(Canvas2D&, double x, double y, double w, double h);
// stops: offset, r, g, b, a repeated
void canvas_fill_linear_gradient(Canvas2D&, rust::Slice<const double> stops, double sx, double sy, double ex, double ey,
                                 bool pad_start, bool pad_end);
void canvas_fill_radial_gradient(Canvas2D&, rust::Slice<const double> stops, double sx, double sy, double sr, double ex,
                                 double ey, double er, bool pad_start, bool pad_end);
void canvas_draw_bitmap(Canvas2D&, const Bitmap&, double x, double y, double w, double h, bool mirrored);
void canvas_draw_retained(Canvas2D&, const RetainedBitmap&, double x, double y, double w, double h, bool mirrored);
bool canvas_draw_dmabuf(Canvas2D&, const DmaBufImage&, double x, double y, double w, double h, bool mirrored);
void canvas_blur_backdrop(Canvas2D&, const Path&, double radius);
void canvas_blur_backdrop_saturated(Canvas2D&, const Path&, double radius, double saturation);
void canvas_blur_backdrop_below_groups(Canvas2D&, const Path&, double radius, double saturation);
void canvas_begin_group(Canvas2D&);
void canvas_end_group(Canvas2D&);
void canvas_draw_text(Canvas2D&, TextLayout&, double x, double y);

} // namespace cutefish_rs_canvas
