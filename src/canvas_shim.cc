#include "cutefish-toolkit/src/canvas.rs.h"

#include <vector>

namespace cutefish_rs_canvas {

namespace ui = cutefish::ui;

namespace {

ui::RectF rc(double x, double y, double w, double h) { return ui::RectF{x, y, w, h}; }
ui::ColorF colf(double r, double g, double b, double a) { return ui::ColorF{r, g, b, a}; }
rust::Vec<double> list(std::initializer_list<double> values)
{
    rust::Vec<double> v;
    for (double d : values)
        v.push_back(d);
    return v;
}
std::vector<ui::GradientStopF> stops_of(rust::Slice<const double> s)
{
    std::vector<ui::GradientStopF> out;
    for (size_t i = 0; i + 4 < s.size(); i += 5)
        out.push_back(ui::GradientStopF{s[i], colf(s[i + 1], s[i + 2], s[i + 3], s[i + 4])});
    return out;
}
cutefish::base::AffineTransform affine(double a, double b, double c, double d, double e, double f)
{
    return cutefish::base::AffineTransform(a, b, c, d, e, f);
}

} // namespace

// ---- RetainedBitmap ----
std::unique_ptr<RetainedBitmap> retained_new(const Bitmap& b)
{
    if (b.isNull())
        return nullptr;
    return std::make_unique<RetainedBitmap>(b);
}
std::unique_ptr<RetainedBitmap> retained_clone(const RetainedBitmap& r) { return std::make_unique<RetainedBitmap>(r); }
int32_t retained_width(const RetainedBitmap& r) { return r.width(); }
int32_t retained_height(const RetainedBitmap& r) { return r.height(); }
size_t retained_byte_count(const RetainedBitmap& r) { return r.byteCount(); }
void retained_update(RetainedBitmap& r, const Bitmap& b, int32_t x, int32_t y, int32_t w, int32_t h)
{
    // The bitmap must have the retained one's size and the rect lie inside it.
    if (b.isNull() || b.width() != r.width() || b.height() != r.height() || w <= 0 || h <= 0 || x < 0 || y < 0
        || x + w > r.width() || y + h > r.height())
        return;
    r.update(b, ui::Rect{x, y, w, h});
}

// ---- DmaBufImage ----
std::unique_ptr<DmaBufImage> dmabuf_new(int32_t width, int32_t height, uint32_t fourcc, uint64_t modifier,
                                        rust::Slice<const PlaneData> planes)
{
    std::vector<DmaBufImage::Plane> list;
    for (const auto& p : planes)
        list.push_back(DmaBufImage::Plane{p.fd, p.offset, p.stride});
    auto image = std::make_unique<DmaBufImage>(width, height, fourcc, modifier, list);
    return image->isNull() ? nullptr : std::move(image);
}
std::unique_ptr<DmaBufImage> dmabuf_clone(const DmaBufImage& i) { return std::make_unique<DmaBufImage>(i); }
int32_t dmabuf_width(const DmaBufImage& i) { return i.width(); }
int32_t dmabuf_height(const DmaBufImage& i) { return i.height(); }
void dmabuf_set_ready_fence(DmaBufImage& i, int32_t fd) { i.setReadyFence(fd); }

// ---- Canvas2D ----
std::unique_ptr<Canvas2D> canvas_over_painter(Painter& p)
{
    auto c = std::make_unique<Canvas2D>(p);
    return c->isValid() ? std::move(c) : nullptr;
}
std::unique_ptr<Canvas2D> canvas_over_bitmap(Bitmap& b)
{
    auto c = std::make_unique<Canvas2D>(b);
    return c->isValid() ? std::move(c) : nullptr;
}
void canvas_save(Canvas2D& c) { c.save(); }
void canvas_restore(Canvas2D& c) { c.restore(); }
rust::Vec<double> canvas_transform(const Canvas2D& c)
{
    const auto& t = c.transform();
    return list({t.m11(), t.m12(), t.m21(), t.m22(), t.dx(), t.dy()});
}
void canvas_set_transform(Canvas2D& c, double a, double b, double cc, double d, double e, double f)
{
    c.setTransform(affine(a, b, cc, d, e, f));
}
void canvas_concat(Canvas2D& c, double a, double b, double cc, double d, double e, double f)
{
    c.concat(affine(a, b, cc, d, e, f));
}
void canvas_translate(Canvas2D& c, double dx, double dy) { c.translate(dx, dy); }
void canvas_scale(Canvas2D& c, double sx, double sy) { c.scale(sx, sy); }
void canvas_rotate(Canvas2D& c, double r) { c.rotate(r); }
double canvas_device_scale(const Canvas2D& c) { return c.deviceScale(); }
void canvas_clip_to_rect(Canvas2D& c, double x, double y, double w, double h) { c.clipToRect(rc(x, y, w, h)); }
void canvas_clip_to_path(Canvas2D& c, const Path& p) { c.clipToPath(p); }
void canvas_clip_to_bitmap(Canvas2D& c, const Bitmap& b, double x, double y, double w, double h, bool m)
{
    c.clipToBitmap(b, rc(x, y, w, h), m);
}
void canvas_clip_to_retained(Canvas2D& c, const RetainedBitmap& b, double x, double y, double w, double h, bool m)
{
    c.clipToBitmap(b, rc(x, y, w, h), m);
}
rust::Vec<double> canvas_clip_bounds(const Canvas2D& c)
{
    auto r = c.clipBounds();
    return list({r.x, r.y, r.width, r.height});
}
void canvas_set_global_alpha(Canvas2D& c, double a) { c.setGlobalAlpha(a); }
double canvas_global_alpha(const Canvas2D& c) { return c.globalAlpha(); }
void canvas_set_composite(Canvas2D& c, int32_t v) { c.setComposite(static_cast<Canvas2D::Composite>(v)); }
void canvas_set_antialias(Canvas2D& c, bool b) { c.setAntialias(b); }
void canvas_set_image_smoothing(Canvas2D& c, int32_t v) { c.setImageSmoothing(static_cast<Canvas2D::Smoothing>(v)); }
void canvas_set_fill_color(Canvas2D& c, double r, double g, double b, double a) { c.setFillColor(colf(r, g, b, a)); }
void canvas_set_stroke_color(Canvas2D& c, double r, double g, double b, double a) { c.setStrokeColor(colf(r, g, b, a)); }
rust::Vec<double> canvas_fill_color(const Canvas2D& c)
{
    const auto& k = c.fillColor();
    return list({k.red, k.green, k.blue, k.alpha});
}
rust::Vec<double> canvas_stroke_color(const Canvas2D& c)
{
    const auto& k = c.strokeColor();
    return list({k.red, k.green, k.blue, k.alpha});
}
void canvas_set_line_width(Canvas2D& c, double w) { c.setLineWidth(w); }
double canvas_line_width(const Canvas2D& c) { return c.lineWidth(); }
void canvas_set_line_cap(Canvas2D& c, int32_t v) { c.setLineCap(static_cast<ui::LineCap>(v)); }
void canvas_set_line_join(Canvas2D& c, int32_t v) { c.setLineJoin(static_cast<ui::LineJoin>(v)); }
void canvas_set_miter_limit(Canvas2D& c, double v) { c.setMiterLimit(v); }
void canvas_set_line_dash(Canvas2D& c, rust::Slice<const double> lengths, double offset)
{
    c.setLineDash(std::vector<double>(lengths.begin(), lengths.end()), offset);
}
void canvas_set_shadow(Canvas2D& c, double dx, double dy, double blur, double r, double g, double b, double a)
{
    c.setShadow(ui::PointF{dx, dy}, blur, colf(r, g, b, a));
}
void canvas_fill_path(Canvas2D& c, const Path& p) { c.fillPath(p); }
void canvas_stroke_path(Canvas2D& c, const Path& p) { c.strokePath(p); }
void canvas_fill_rect(Canvas2D& c, double x, double y, double w, double h) { c.fillRect(rc(x, y, w, h)); }
void canvas_stroke_rect(Canvas2D& c, double x, double y, double w, double h) { c.strokeRect(rc(x, y, w, h)); }
void canvas_clear_rect(Canvas2D& c, double x, double y, double w, double h) { c.clearRect(rc(x, y, w, h)); }
void canvas_fill_linear_gradient(Canvas2D& c, rust::Slice<const double> stops, double sx, double sy, double ex,
                                 double ey, bool ps, bool pe)
{
    c.fillLinearGradient(stops_of(stops), ui::PointF{sx, sy}, ui::PointF{ex, ey}, ps, pe);
}
void canvas_fill_radial_gradient(Canvas2D& c, rust::Slice<const double> stops, double sx, double sy, double sr,
                                 double ex, double ey, double er, bool ps, bool pe)
{
    c.fillRadialGradient(stops_of(stops), ui::PointF{sx, sy}, sr, ui::PointF{ex, ey}, er, ps, pe);
}
void canvas_draw_bitmap(Canvas2D& c, const Bitmap& b, double x, double y, double w, double h, bool m)
{
    if (!b.isNull())
        c.drawBitmap(b, rc(x, y, w, h), m);
}
void canvas_draw_retained(Canvas2D& c, const RetainedBitmap& b, double x, double y, double w, double h, bool m)
{
    c.drawBitmap(b, rc(x, y, w, h), m);
}
bool canvas_draw_dmabuf(Canvas2D& c, const DmaBufImage& i, double x, double y, double w, double h, bool m)
{
    return c.drawDmaBufImage(i, rc(x, y, w, h), m);
}
void canvas_blur_backdrop(Canvas2D& c, const Path& p, double r) { c.blurBackdrop(p, r); }
void canvas_blur_backdrop_saturated(Canvas2D& c, const Path& p, double r, double s) { c.blurBackdrop(p, r, s); }
void canvas_blur_backdrop_below_groups(Canvas2D& c, const Path& p, double r, double s)
{
    c.blurBackdropBelowGroups(p, r, s);
}
void canvas_begin_group(Canvas2D& c) { c.beginGroup(); }
void canvas_end_group(Canvas2D& c) { c.endGroup(); }
void canvas_draw_text(Canvas2D& c, TextLayout& l, double x, double y) { c.drawText(l, ui::PointF{x, y}); }

} // namespace cutefish_rs_canvas
