#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "base/transform.h"
#include "ui/animated_image.h"
#include "ui/image.h"
#include "ui/painter.h"
#include "ui/path.h"
#include "ui/window.h"

namespace cutefish_rs_painter {

using cutefish::ui::AnimatedImage;
using cutefish::ui::Image;
using cutefish::ui::Painter;
using cutefish::ui::Path;
using cutefish::ui::Window;

struct UnitCb;
struct AnimBoolCb;

// ---- Path (fill rule: 0 winding, 1 even-odd) ----
std::unique_ptr<Path> path_new();
std::unique_ptr<Path> path_clone(const Path&);
void path_move_to(Path&, double x, double y);
void path_line_to(Path&, double x, double y);
void path_quad_to(Path&, double cx, double cy, double x, double y);
void path_cubic_to(Path&, double c1x, double c1y, double c2x, double c2y, double x, double y);
void path_close(Path&);
void path_arc_to(Path&, double x, double y, double w, double h, double start_angle, double sweep);
void path_add_rect(Path&, double x, double y, double w, double h);
void path_add_rounded_rect(Path&, double x, double y, double w, double h, double rx, double ry);
void path_add_ellipse(Path&, double x, double y, double w, double h);
// `points` is x, y pairs.
void path_add_polygon(Path&, rust::Slice<const double> points, bool close);
void path_add_path(Path&, const Path& other);
int32_t path_fill_rule(const Path&);
void path_set_fill_rule(Path&, int32_t rule);
bool path_is_empty(const Path&);
void path_clear(Path&);
rust::Vec<double> path_bounding_rect(const Path&);
rust::Vec<double> path_control_point_rect(const Path&);
bool path_contains(const Path&, double x, double y);
// Triples of type (0 move, 1 line, 2 curve, 3 curve data), x, y.
rust::Vec<double> path_elements(const Path&);
void path_translate(Path&, double dx, double dy);
std::unique_ptr<Path> path_translated(const Path&, double dx, double dy);
std::unique_ptr<Path> path_transformed(const Path&, double m11, double m12, double m21, double m22, double dx, double dy);
// For each polygon its point count, then its x, y pairs.
rust::Vec<double> path_to_subpath_polygons(const Path&, double tolerance);
std::unique_ptr<Path> path_united(const Path&, const Path&);
std::unique_ptr<Path> path_intersected(const Path&, const Path&);
std::unique_ptr<Path> path_subtracted(const Path&, const Path&);
std::unique_ptr<Path> path_stroked(const Path&, double width, int32_t cap, int32_t join, double miter_limit);
bool path_equals(const Path&, const Path&);

// ---- windows with shapes ----
void window_set_body_shape(Window&, const Path&);
void window_set_background_blur_shape(Window&, const Path&);
void window_set_subsurface_blur_shape(Window&, const Path&);

// ---- Painter. Corners: 0 circular, 1 continuous. Caps: 0 butt, 1 round, 2 square. Joins: 0 miter, 1 round, 2 bevel.
// A gradient is start x, y, end x, y with stop positions and colours.
double painter_scale(const Painter&);
void painter_save(Painter&);
void painter_restore(Painter&);
void painter_translate(Painter&, double x, double y);
void painter_rotate(Painter&, double degrees, double cx, double cy);
rust::Vec<double> painter_offset(const Painter&);
void painter_multiply_opacity(Painter&, double);
double painter_opacity(const Painter&);
void painter_clip(Painter&, double x, double y, double w, double h);
rust::Vec<double> painter_clip_bounds(const Painter&);
rust::Vec<double> painter_clip_rects(const Painter&);
void painter_clip_rounded_rect(Painter&, double x, double y, double w, double h, double radius, int32_t corners);
int32_t painter_to_device(const Painter&, double logical);
rust::Vec<int32_t> painter_device_rect(const Painter&, double x, double y, double w, double h);
int32_t painter_border_width(const Painter&, double logical);
rust::Vec<int32_t> painter_snapped_rect(const Painter&, double x, double y, double w, double h);
void painter_fill_rect(Painter&, double x, double y, double w, double h, uint32_t argb);
void painter_draw_rounded_rect(Painter&, double x, double y, double w, double h, double radius, double inset,
                               int32_t corners, uint32_t fill, double border_width, uint32_t border);
void painter_fill_rounded_rect(Painter&, double x, double y, double w, double h, double radius, uint32_t argb,
                               int32_t corners);
void painter_fill_rounded_rect_gradient(Painter&, double x, double y, double w, double h, double radius,
                                        rust::Slice<const double> line, rust::Slice<const double> positions,
                                        rust::Slice<const uint32_t> colors, int32_t corners);
void painter_draw_smooth_rectangle(Painter&, double x, double y, double w, double h, double radius, uint32_t fill,
                                   double border_width, uint32_t border);
void painter_fill_device_rounded_rect(Painter&, int32_t x, int32_t y, int32_t w, int32_t h, double radius_px,
                                      uint32_t argb);
void painter_stroke_device_rounded_rect(Painter&, int32_t x, int32_t y, int32_t w, int32_t h, double radius_px,
                                        uint32_t argb, double width_px);
void painter_stroke_rounded_rect(Painter&, double x, double y, double w, double h, double radius, uint32_t argb,
                                 int32_t width_px, int32_t corners);
void painter_fill_ellipse(Painter&, double x, double y, double w, double h, uint32_t argb);
void painter_draw_shadow(Painter&, double x, double y, double w, double h, double radius, double sigma, uint32_t argb,
                         double ox, double oy);
void painter_draw_outer_shadow(Painter&, double x, double y, double w, double h, double radius, int32_t corners,
                               double sigma, uint32_t argb, double ox, double oy);
void painter_draw_horizontal_line(Painter&, double x, double y, double width, uint32_t argb, int32_t width_px);
void painter_draw_vertical_line(Painter&, double x, double y, double height, uint32_t argb, int32_t width_px);
void painter_draw_line(Painter&, double x1, double y1, double x2, double y2, uint32_t argb, double width_px);
void painter_draw_image(Painter&, const Image&, double x, double y, double w, double h);
void painter_fill_path(Painter&, const Path&, uint32_t argb);
void painter_fill_path_gradient(Painter&, const Path&, rust::Slice<const double> line,
                                rust::Slice<const double> positions, rust::Slice<const uint32_t> colors);
void painter_stroke_path(Painter&, const Path&, uint32_t argb, double width, int32_t cap, int32_t join);
void painter_draw_svg(Painter&, rust::Str file, double x, double y, double w, double h, bool has_tint, uint32_t tint);

// ---- AnimatedImage ----
std::unique_ptr<AnimatedImage> make_animated_image(Window&);
void animated_load(AnimatedImage&, rust::Str path);
bool animated_is_loaded(const AnimatedImage&);
rust::Vec<int32_t> animated_size(const AnimatedImage&);
int32_t animated_frame_count(const AnimatedImage&);
int32_t animated_current_frame(const AnimatedImage&);
int32_t animated_loop_count(const AnimatedImage&);
void animated_set_playing(AnimatedImage&, bool);
bool animated_is_playing(const AnimatedImage&);
void animated_jump_to_frame(AnimatedImage&, int32_t);
void animated_draw(const AnimatedImage&, Painter&, double x, double y, double w, double h, bool smooth);
void animated_on_loaded(AnimatedImage&, rust::Box<AnimBoolCb>);
void animated_on_frame_changed(AnimatedImage&, rust::Box<UnitCb>);

} // namespace cutefish_rs_painter
