#include "cutefish-toolkit/src/images.rs.h"

#include <string>

namespace cutefish_rs_images {

namespace ui = cutefish::ui;

namespace {

std::string str(rust::Str s) { return std::string(s.data(), s.size()); }

ui::Bitmap::Format fmt(int32_t f) { return static_cast<ui::Bitmap::Format>(f); }

cutefish::base::Size box(int32_t w, int32_t h) { return cutefish::base::Size(w, h); }

std::unique_ptr<Bitmap> boxed(Bitmap b)
{
    if (b.isNull())
        return nullptr;
    return std::make_unique<Bitmap>(std::move(b));
}

rust::Vec<uint8_t> vec(const std::string& s)
{
    rust::Vec<uint8_t> out;
    out.reserve(s.size());
    for (unsigned char c : s)
        out.push_back(c);
    return out;
}

const uint8_t g_empty8[1] = {0};
const uint32_t g_empty32[1] = {0};

#define NON(T) if (auto* self = dynamic_cast<ui::T*>(&view))

} // namespace

// ---- Bitmap ----

void window_set_cursor_image(ui::Window& w, const Bitmap& b, int32_t scale, double hx, double hy)
{
    if (!b.isNull())
        w.setCursorImage(b, scale < 1 ? 1 : scale, ui::PointF{hx, hy});
}
std::unique_ptr<Image> window_grab(ui::Window& w, uint64_t t) { return std::make_unique<Image>(w.grab(t)); }
std::unique_ptr<Bitmap> view_grab(ui::View& v, double scale, double sx, double sy)
{
    return boxed(v.grab(scale, ui::PointF{sx, sy}));
}
std::unique_ptr<Bitmap> bitmap_new(int32_t w, int32_t h, int32_t f)
{
    if (w <= 0 || h <= 0 || w > 32768 || h > 32768)
        return nullptr;
    return boxed(Bitmap(w, h, fmt(f)));
}
std::unique_ptr<Bitmap> bitmap_copy_of(rust::Slice<const uint8_t> pixels, int32_t w, int32_t h, size_t stride, int32_t f)
{
    const size_t bpp = Bitmap::bytesPerPixel(fmt(f));
    if (w <= 0 || h <= 0 || stride < size_t(w) * bpp || pixels.size() < stride * size_t(h - 1) + size_t(w) * bpp)
        return nullptr;
    return boxed(Bitmap::copyOf(pixels.data(), w, h, stride, fmt(f)));
}
std::unique_ptr<Bitmap> bitmap_decode_file(rust::Str path, int32_t bw, int32_t bh, int32_t scaling, bool auto_transform)
{
    return boxed(Bitmap::decodeFile(str(path), box(bw, bh), static_cast<Bitmap::Scaling>(scaling), auto_transform));
}
std::unique_ptr<Bitmap> bitmap_decode(rust::Slice<const uint8_t> bytes, int32_t bw, int32_t bh, int32_t scaling,
                                      bool auto_transform)
{
    std::string_view view(reinterpret_cast<const char*>(bytes.data()), bytes.size());
    return boxed(Bitmap::decode(view, box(bw, bh), static_cast<Bitmap::Scaling>(scaling), auto_transform));
}
std::unique_ptr<Bitmap> bitmap_clone(const Bitmap& b) { return std::make_unique<Bitmap>(b); }
int32_t bitmap_width(const Bitmap& b) { return b.width(); }
int32_t bitmap_height(const Bitmap& b) { return b.height(); }
int32_t bitmap_format(const Bitmap& b) { return static_cast<int32_t>(b.format()); }
size_t bitmap_stride(const Bitmap& b) { return b.stride(); }
rust::Slice<const uint8_t> bitmap_bytes(const Bitmap& b)
{
    if (b.isNull())
        return rust::Slice<const uint8_t>(g_empty8, 0);
    return rust::Slice<const uint8_t>(b.constBits(), b.sizeInBytes());
}
rust::Slice<uint8_t> bitmap_bytes_mut(Bitmap& b)
{
    static uint8_t dummy[1] = {0};
    if (b.isNull())
        return rust::Slice<uint8_t>(dummy, 0);
    return rust::Slice<uint8_t>(b.bits(), b.sizeInBytes());
}
uint32_t bitmap_pixel(const Bitmap& b, int32_t x, int32_t y)
{
    if (b.isNull() || x < 0 || y < 0 || x >= b.width() || y >= b.height())
        return 0;
    return b.pixel(x, y);
}
void bitmap_set_pixel(Bitmap& b, int32_t x, int32_t y, uint32_t argb)
{
    if (!b.isNull() && x >= 0 && y >= 0 && x < b.width() && y < b.height())
        b.setPixel(x, y, argb);
}
void bitmap_fill(Bitmap& b, uint32_t argb)
{
    if (!b.isNull())
        b.fill(argb);
}
std::unique_ptr<Bitmap> bitmap_converted(const Bitmap& b, int32_t f) { return boxed(b.converted(fmt(f))); }
std::unique_ptr<Bitmap> bitmap_scaled(const Bitmap& b, int32_t w, int32_t h, bool smooth)
{
    if (w <= 0 || h <= 0 || w > 32768 || h > 32768)
        return nullptr;
    return boxed(b.scaled(w, h, smooth));
}
std::unique_ptr<Bitmap> bitmap_copy_rect(const Bitmap& b, int32_t x, int32_t y, int32_t w, int32_t h)
{
    return boxed(b.copy(cutefish::base::Rect(x, y, w, h)));
}
std::unique_ptr<Bitmap> bitmap_mirrored(const Bitmap& b, bool h, bool v) { return boxed(b.mirrored(h, v)); }
bool bitmap_save_png(const Bitmap& b, rust::Str path) { return b.savePng(str(path)); }
rust::Vec<uint8_t> bitmap_encode_png(const Bitmap& b)
{
    auto png = b.encodePng();
    return png ? vec(*png) : rust::Vec<uint8_t>();
}
bool bitmap_equals(const Bitmap& a, const Bitmap& b) { return a == b; }

// ---- Image ----

std::unique_ptr<Image> image_new(int32_t w, int32_t h)
{
    if (w <= 0 || h <= 0 || w > 32768 || h > 32768)
        return nullptr;
    return std::make_unique<Image>(w, h);
}
std::unique_ptr<Image> image_from_file(rust::Str path)
{
    auto image = std::make_unique<Image>(Image::fromFile(str(path)));
    if (image->isNull())
        return nullptr;
    return image;
}
std::unique_ptr<Image> image_clone(const Image& i) { return std::make_unique<Image>(i); }
int32_t image_width(const Image& i) { return i.width(); }
int32_t image_height(const Image& i) { return i.height(); }
rust::Slice<const uint32_t> image_pixels(const Image& i)
{
    if (i.isNull())
        return rust::Slice<const uint32_t>(g_empty32, 0);
    return rust::Slice<const uint32_t>(i.bits(), size_t(i.width()) * size_t(i.height()));
}
rust::Slice<uint32_t> image_pixels_mut(Image& i)
{
    static uint32_t dummy[1] = {0};
    if (i.isNull())
        return rust::Slice<uint32_t>(dummy, 0);
    return rust::Slice<uint32_t>(i.bits(), size_t(i.width()) * size_t(i.height()));
}
bool image_save_png(const Image& i, rust::Str path) { return i.savePng(str(path)); }
rust::Vec<uint8_t> image_encode_png(const Image& i) { return vec(i.encodePng()); }

// ---- views ----

std::unique_ptr<View> make_icon(rust::Str name, double size) { return std::make_unique<ui::Icon>(str(name), size); }
void icon_register_glyph(rust::Str name, rust::Str svg) { ui::Icon::registerGlyph(str(name), str(svg)); }
void icon_set_icon_name(View& view, rust::Str n) { NON(Icon) self->setIconName(str(n)); }
rust::String icon_icon_name(const View& view)
{
    if (auto* self = dynamic_cast<const ui::Icon*>(&view))
        return rust::String(self->iconName());
    return rust::String();
}
void icon_set_color(View& view, bool has, uint32_t argb)
{
    NON(Icon)
    {
        if (has)
            self->setColor(ui::ColorRecipe(ui::Color::fromArgb(argb)));
        else
            self->setColor(std::nullopt);
    }
}
void icon_set_size(View& view, double s) { NON(Icon) self->setSize(s); }
void image_view_set_image(View& view, const Image& image, double ratio) { NON(ImageView) self->setImage(image, ratio); }

} // namespace cutefish_rs_images
