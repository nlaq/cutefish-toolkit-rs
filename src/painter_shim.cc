#include "cutefish-toolkit/src/painter.rs.h"

#include <string>
#include <vector>

namespace cutefish_rs_painter {

namespace ui = cutefish::ui;

namespace {

rust::Vec<double> nums(std::initializer_list<double> values)
{
    rust::Vec<double> out;
    for (double v : values)
        out.push_back(v);
    return out;
}
rust::Vec<int32_t> ints(std::initializer_list<int32_t> values)
{
    rust::Vec<int32_t> out;
    for (int32_t v : values)
        out.push_back(v);
    return out;
}
rust::Vec<double> rect_vec(const ui::RectF& r) { return nums({r.x, r.y, r.width, r.height}); }
ui::RectF rc(double x, double y, double w, double h) { return ui::RectF{x, y, w, h}; }
ui::Color col(uint32_t argb) { return ui::Color::fromArgb(argb); }
ui::Corners corners(int32_t c) { return c == 1 ? ui::Corners::Continuous : ui::Corners::Circular; }

std::unique_ptr<Path> boxed(Path p) { return std::make_unique<Path>(std::move(p)); }

std::optional<ui::LinearGradient> gradient(rust::Slice<const double> line, rust::Slice<const double> positions,
                                           rust::Slice<const uint32_t> colors)
{
    if (line.size() < 4 || positions.size() != colors.size() || positions.empty())
        return std::nullopt;
    ui::LinearGradient g;
    g.start = ui::PointF{line[0], line[1]};
    g.end = ui::PointF{line[2], line[3]};
    for (size_t i = 0; i < positions.size(); ++i)
        g.stops.push_back(ui::GradientStop{positions[i], col(colors[i])});
    return g;
}

template<typename Cb, typename Call, typename... Args>
auto wrap(rust::Box<Cb> box, Call call)
{
    auto shared = std::make_shared<rust::Box<Cb>>(std::move(box));
    return [shared, call](Args... args) { return call(**shared, args...); };
}

} // namespace

// ---- Path ----

std::unique_ptr<Path> path_new() { return std::make_unique<Path>(); }
std::unique_ptr<Path> path_clone(const Path& p) { return std::make_unique<Path>(p); }
void path_move_to(Path& p, double x, double y) { p.moveTo(x, y); }
void path_line_to(Path& p, double x, double y) { p.lineTo(x, y); }
void path_quad_to(Path& p, double cx, double cy, double x, double y) { p.quadTo(cx, cy, x, y); }
void path_cubic_to(Path& p, double a, double b, double c, double d, double x, double y) { p.cubicTo(a, b, c, d, x, y); }
void path_close(Path& p) { p.close(); }
void path_arc_to(Path& p, double x, double y, double w, double h, double start, double sweep)
{
    p.arcTo(rc(x, y, w, h), start, sweep);
}
void path_add_rect(Path& p, double x, double y, double w, double h) { p.addRect(rc(x, y, w, h)); }
void path_add_rounded_rect(Path& p, double x, double y, double w, double h, double rx, double ry)
{
    p.addRoundedRect(rc(x, y, w, h), rx, ry);
}
void path_add_ellipse(Path& p, double x, double y, double w, double h) { p.addEllipse(rc(x, y, w, h)); }
void path_add_polygon(Path& p, rust::Slice<const double> points, bool close)
{
    std::vector<ui::PointF> v;
    for (size_t i = 0; i + 1 < points.size(); i += 2)
        v.push_back(ui::PointF{points[i], points[i + 1]});
    p.addPolygon(v, close);
}
void path_add_path(Path& p, const Path& other) { p.addPath(other); }
int32_t path_fill_rule(const Path& p) { return static_cast<int32_t>(p.fillRule()); }
void path_set_fill_rule(Path& p, int32_t rule) { p.setFillRule(static_cast<Path::FillRule>(rule)); }
bool path_is_empty(const Path& p) { return p.isEmpty(); }
void path_clear(Path& p) { p.clear(); }
rust::Vec<double> path_bounding_rect(const Path& p) { return rect_vec(p.boundingRect()); }
rust::Vec<double> path_control_point_rect(const Path& p) { return rect_vec(p.controlPointRect()); }
bool path_contains(const Path& p, double x, double y) { return p.contains(ui::PointF{x, y}); }
rust::Vec<double> path_elements(const Path& p)
{
    rust::Vec<double> out;
    for (const auto& e : p.elements()) {
        out.push_back(double(static_cast<int>(e.type)));
        out.push_back(e.x);
        out.push_back(e.y);
    }
    return out;
}
void path_translate(Path& p, double dx, double dy) { p.translate(dx, dy); }
std::unique_ptr<Path> path_translated(const Path& p, double dx, double dy) { return boxed(p.translated(dx, dy)); }
std::unique_ptr<Path> path_transformed(const Path& p, double a, double b, double c, double d, double dx, double dy)
{
    return boxed(p.transformed(cutefish::base::AffineTransform(a, b, c, d, dx, dy)));
}
rust::Vec<double> path_to_subpath_polygons(const Path& p, double tolerance)
{
    rust::Vec<double> out;
    for (const auto& polygon : p.toSubpathPolygons(tolerance)) {
        out.push_back(double(polygon.size()));
        for (const auto& pt : polygon) {
            out.push_back(pt.x);
            out.push_back(pt.y);
        }
    }
    return out;
}
std::unique_ptr<Path> path_united(const Path& a, const Path& b) { return boxed(a.united(b)); }
std::unique_ptr<Path> path_intersected(const Path& a, const Path& b) { return boxed(a.intersected(b)); }
std::unique_ptr<Path> path_subtracted(const Path& a, const Path& b) { return boxed(a.subtracted(b)); }
std::unique_ptr<Path> path_stroked(const Path& p, double width, int32_t cap, int32_t join, double miter)
{
    return boxed(p.stroked(width, static_cast<ui::LineCap>(cap), static_cast<ui::LineJoin>(join), miter));
}
bool path_equals(const Path& a, const Path& b) { return a == b; }

// ---- windows with shapes ----

void window_set_body_shape(Window& w, const Path& p) { w.setBodyShape(p); }
void window_set_background_blur_shape(Window& w, const Path& p) { w.setBackgroundBlurShape(p); }
void window_set_subsurface_blur_shape(Window& w, const Path& p) { w.setSubsurfaceBlurShape(p); }

// ---- Painter ----

double painter_scale(const Painter& p) { return p.scale(); }
void painter_save(Painter& p) { p.save(); }
void painter_restore(Painter& p) { p.restore(); }
void painter_translate(Painter& p, double x, double y) { p.translate(ui::PointF{x, y}); }
void painter_rotate(Painter& p, double degrees, double cx, double cy) { p.rotate(degrees, ui::PointF{cx, cy}); }
rust::Vec<double> painter_offset(const Painter& p) { return nums({p.offset().x, p.offset().y}); }
void painter_multiply_opacity(Painter& p, double v) { p.multiplyOpacity(v); }
double painter_opacity(const Painter& p) { return p.opacity(); }
void painter_clip(Painter& p, double x, double y, double w, double h) { p.clip(rc(x, y, w, h)); }
rust::Vec<double> painter_clip_bounds(const Painter& p) { return rect_vec(p.clipBounds()); }
rust::Vec<double> painter_clip_rects(const Painter& p)
{
    rust::Vec<double> out;
    for (const auto& r : p.clipRects())
        for (double v : {r.x, r.y, r.width, r.height})
            out.push_back(v);
    return out;
}
void painter_clip_rounded_rect(Painter& p, double x, double y, double w, double h, double radius, int32_t c)
{
    p.clipRoundedRect(rc(x, y, w, h), radius, corners(c));
}
int32_t painter_to_device(const Painter& p, double logical) { return p.toDevice(logical); }
rust::Vec<int32_t> painter_device_rect(const Painter& p, double x, double y, double w, double h)
{
    auto r = p.deviceRect(rc(x, y, w, h));
    return ints({r.x, r.y, r.width, r.height});
}
int32_t painter_border_width(const Painter& p, double logical) { return p.borderWidth(logical); }
rust::Vec<int32_t> painter_snapped_rect(const Painter& p, double x, double y, double w, double h)
{
    auto r = p.snappedRect(rc(x, y, w, h));
    return ints({r.x, r.y, r.width, r.height});
}
void painter_fill_rect(Painter& p, double x, double y, double w, double h, uint32_t argb)
{
    p.fillRect(rc(x, y, w, h), col(argb));
}
void painter_draw_rounded_rect(Painter& p, double x, double y, double w, double h, double radius, double inset,
                               int32_t c, uint32_t fill, double border_width, uint32_t border)
{
    ui::RoundedShape shape;
    shape.radius = radius;
    shape.inset = inset;
    shape.corners = corners(c);
    p.drawRoundedRect(rc(x, y, w, h), shape, col(fill), border_width, col(border));
}
void painter_fill_rounded_rect(Painter& p, double x, double y, double w, double h, double radius, uint32_t argb,
                               int32_t c)
{
    p.fillRoundedRect(rc(x, y, w, h), radius, col(argb), corners(c));
}
void painter_fill_rounded_rect_gradient(Painter& p, double x, double y, double w, double h, double radius,
                                        rust::Slice<const double> line, rust::Slice<const double> positions,
                                        rust::Slice<const uint32_t> colors, int32_t c)
{
    if (auto g = gradient(line, positions, colors))
        p.fillRoundedRect(rc(x, y, w, h), radius, *g, corners(c));
}
void painter_draw_smooth_rectangle(Painter& p, double x, double y, double w, double h, double radius, uint32_t fill,
                                   double border_width, uint32_t border)
{
    p.drawSmoothRectangle(rc(x, y, w, h), radius, col(fill), border_width, col(border));
}
void painter_fill_device_rounded_rect(Painter& p, int32_t x, int32_t y, int32_t w, int32_t h, double radius_px,
                                      uint32_t argb)
{
    p.fillDeviceRoundedRect(ui::Rect{x, y, w, h}, radius_px, col(argb));
}
void painter_stroke_device_rounded_rect(Painter& p, int32_t x, int32_t y, int32_t w, int32_t h, double radius_px,
                                        uint32_t argb, double width_px)
{
    p.strokeDeviceRoundedRect(ui::Rect{x, y, w, h}, radius_px, col(argb), width_px);
}
void painter_stroke_rounded_rect(Painter& p, double x, double y, double w, double h, double radius, uint32_t argb,
                                 int32_t width_px, int32_t c)
{
    p.strokeRoundedRect(rc(x, y, w, h), radius, col(argb), width_px, corners(c));
}
void painter_fill_ellipse(Painter& p, double x, double y, double w, double h, uint32_t argb)
{
    p.fillEllipse(rc(x, y, w, h), col(argb));
}
void painter_draw_shadow(Painter& p, double x, double y, double w, double h, double radius, double sigma,
                         uint32_t argb, double ox, double oy)
{
    p.drawShadow(rc(x, y, w, h), radius, sigma, col(argb), ui::PointF{ox, oy});
}
void painter_draw_outer_shadow(Painter& p, double x, double y, double w, double h, double radius, int32_t c,
                               double sigma, uint32_t argb, double ox, double oy)
{
    p.drawOuterShadow(rc(x, y, w, h), radius, corners(c), sigma, col(argb), ui::PointF{ox, oy});
}
void painter_draw_horizontal_line(Painter& p, double x, double y, double width, uint32_t argb, int32_t width_px)
{
    p.drawHorizontalLine(x, y, width, col(argb), width_px);
}
void painter_draw_vertical_line(Painter& p, double x, double y, double height, uint32_t argb, int32_t width_px)
{
    p.drawVerticalLine(x, y, height, col(argb), width_px);
}
void painter_draw_line(Painter& p, double x1, double y1, double x2, double y2, uint32_t argb, double width_px)
{
    p.drawLine(ui::PointF{x1, y1}, ui::PointF{x2, y2}, col(argb), width_px);
}
void painter_draw_image(Painter& p, const Image& image, double x, double y, double w, double h)
{
    if (!image.isNull())
        p.drawImage(image, rc(x, y, w, h));
}
void painter_fill_path(Painter& p, const Path& path, uint32_t argb) { p.fillPath(path, col(argb)); }
void painter_fill_path_gradient(Painter& p, const Path& path, rust::Slice<const double> line,
                                rust::Slice<const double> positions, rust::Slice<const uint32_t> colors)
{
    if (auto g = gradient(line, positions, colors))
        p.fillPath(path, *g);
}
void painter_stroke_path(Painter& p, const Path& path, uint32_t argb, double width, int32_t cap, int32_t join)
{
    p.strokePath(path, col(argb), width, static_cast<ui::LineCap>(cap), static_cast<ui::LineJoin>(join));
}
void painter_draw_svg(Painter& p, rust::Str file, double x, double y, double w, double h, bool has_tint, uint32_t tint)
{
    std::optional<ui::Color> t;
    if (has_tint)
        t = col(tint);
    p.drawSvg(std::string(file.data(), file.size()), rc(x, y, w, h), t);
}

// ---- AnimatedImage ----

std::unique_ptr<AnimatedImage> make_animated_image(Window& w) { return std::make_unique<AnimatedImage>(&w); }
void animated_load(AnimatedImage& a, rust::Str path) { a.load(std::string(path.data(), path.size())); }
bool animated_is_loaded(const AnimatedImage& a) { return a.isLoaded(); }
rust::Vec<int32_t> animated_size(const AnimatedImage& a)
{
    auto s = a.size();
    return ints({s.width(), s.height()});
}
int32_t animated_frame_count(const AnimatedImage& a) { return a.frameCount(); }
int32_t animated_current_frame(const AnimatedImage& a) { return a.currentFrame(); }
int32_t animated_loop_count(const AnimatedImage& a) { return a.loopCount(); }
void animated_set_playing(AnimatedImage& a, bool v) { a.setPlaying(v); }
bool animated_is_playing(const AnimatedImage& a) { return a.isPlaying(); }
void animated_jump_to_frame(AnimatedImage& a, int32_t f) { a.jumpToFrame(f); }
void animated_draw(const AnimatedImage& a, Painter& p, double x, double y, double w, double h, bool smooth)
{
    a.draw(p, rc(x, y, w, h), smooth);
}
void animated_on_loaded(AnimatedImage& a, rust::Box<AnimBoolCb> cb)
{
    a.onLoaded = wrap<AnimBoolCb, void (*)(AnimBoolCb&, bool), bool>(std::move(cb), call_bool);
}
void animated_on_frame_changed(AnimatedImage& a, rust::Box<UnitCb> cb)
{
    a.onFrameChanged = wrap<UnitCb, void (*)(UnitCb&)>(std::move(cb), call_unit);
}

} // namespace cutefish_rs_painter
