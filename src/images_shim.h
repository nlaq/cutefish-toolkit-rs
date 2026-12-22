#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/bitmap.h"
#include "ui/icon.h"
#include "ui/image.h"
#include "ui/image_view.h"
#include "ui/window.h"

namespace cutefish_rs_images {

using cutefish::ui::Bitmap;
using cutefish::ui::Image;
using cutefish::ui::View;

// ---- Bitmap (format: 0 argb32 premultiplied, 1 rgba8888 premultiplied, 2 alpha8) ----
void window_set_cursor_image(cutefish::ui::Window&, const Bitmap&, int32_t scale, double hot_x, double hot_y);
std::unique_ptr<Image> window_grab(cutefish::ui::Window&, uint64_t frame_time_ns);
std::unique_ptr<Bitmap> view_grab(cutefish::ui::View&, double scale, double shift_x, double shift_y);
std::unique_ptr<Bitmap> bitmap_new(int32_t width, int32_t height, int32_t format);
std::unique_ptr<Bitmap> bitmap_copy_of(rust::Slice<const uint8_t> pixels, int32_t width, int32_t height, size_t stride,
                                       int32_t format);
// `box_width`/`box_height` of 0 decode at full size. Scaling: 0 stretch, 1 fit, 2 cover.
std::unique_ptr<Bitmap> bitmap_decode_file(rust::Str path, int32_t box_width, int32_t box_height, int32_t scaling,
                                           bool auto_transform);
std::unique_ptr<Bitmap> bitmap_decode(rust::Slice<const uint8_t> bytes, int32_t box_width, int32_t box_height,
                                      int32_t scaling, bool auto_transform);
std::unique_ptr<Bitmap> bitmap_clone(const Bitmap&);
int32_t bitmap_width(const Bitmap&);
int32_t bitmap_height(const Bitmap&);
int32_t bitmap_format(const Bitmap&);
size_t bitmap_stride(const Bitmap&);
rust::Slice<const uint8_t> bitmap_bytes(const Bitmap&);
rust::Slice<uint8_t> bitmap_bytes_mut(Bitmap&);
uint32_t bitmap_pixel(const Bitmap&, int32_t x, int32_t y);
void bitmap_set_pixel(Bitmap&, int32_t x, int32_t y, uint32_t argb);
void bitmap_fill(Bitmap&, uint32_t argb);
std::unique_ptr<Bitmap> bitmap_converted(const Bitmap&, int32_t format);
std::unique_ptr<Bitmap> bitmap_scaled(const Bitmap&, int32_t width, int32_t height, bool smooth);
std::unique_ptr<Bitmap> bitmap_copy_rect(const Bitmap&, int32_t x, int32_t y, int32_t width, int32_t height);
std::unique_ptr<Bitmap> bitmap_mirrored(const Bitmap&, bool horizontal, bool vertical);
bool bitmap_save_png(const Bitmap&, rust::Str path);
rust::Vec<uint8_t> bitmap_encode_png(const Bitmap&);
bool bitmap_equals(const Bitmap&, const Bitmap&);

// ---- Image (straight ARGB32 pixels) ----
std::unique_ptr<Image> image_new(int32_t width, int32_t height);
std::unique_ptr<Image> image_from_file(rust::Str path);
std::unique_ptr<Image> image_clone(const Image&);
int32_t image_width(const Image&);
int32_t image_height(const Image&);
rust::Slice<const uint32_t> image_pixels(const Image&);
rust::Slice<uint32_t> image_pixels_mut(Image&);
bool image_save_png(const Image&, rust::Str path);
rust::Vec<uint8_t> image_encode_png(const Image&);

// ---- views ----
std::unique_ptr<View> make_icon(rust::Str name, double size);
void icon_register_glyph(rust::Str name, rust::Str svg);
void icon_set_icon_name(View&, rust::Str);
rust::String icon_icon_name(const View&);
void icon_set_color(View&, bool has, uint32_t argb);
void icon_set_size(View&, double);
void image_view_set_image(View&, const Image&, double device_pixel_ratio);

} // namespace cutefish_rs_images
