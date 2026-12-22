#include "cutefish-toolkit/src/text.rs.h"

#include <string>
#include <string_view>

#include "ui/text_configuration.h"

namespace cutefish_rs_text {

namespace ui = cutefish::ui;

namespace {

std::string str(rust::Str s) { return std::string(s.data(), s.size()); }
ui::Color col(uint32_t argb) { return ui::Color::fromArgb(argb); }

ui::FontSpec spec(const FontData& f)
{
    ui::FontSpec s;
    s.family = std::string(f.family);
    s.pointSize = f.point_size;
    s.bold = f.bold;
    s.italic = f.italic;
    return s;
}

FontData font_data(const ui::FontSpec& s)
{
    FontData f;
    f.family = rust::String(s.family);
    f.point_size = s.pointSize;
    f.bold = s.bold;
    f.italic = s.italic;
    return f;
}

std::u32string utf32(rust::Str s)
{
    std::u32string out;
    const auto* p = reinterpret_cast<const unsigned char*>(s.data());
    size_t n = s.size();
    for (size_t i = 0; i < n;) {
        unsigned c = p[i];
        int extra = c < 0x80 ? 0 : (c >> 5) == 6 ? 1 : (c >> 4) == 14 ? 2 : (c >> 3) == 30 ? 3 : 0;
        char32_t cp = extra == 0 ? c : extra == 1 ? (c & 0x1f) : extra == 2 ? (c & 0x0f) : (c & 0x07);
        for (int k = 1; k <= extra && i + k < n; ++k)
            cp = (cp << 6) | (p[i + k] & 0x3f);
        out.push_back(cp);
        i += extra + 1;
    }
    return out;
}

ui::FontFace face(const FaceData& d)
{
    ui::FontFace f;
    f.index = d.index;
    f.family = std::string(d.family);
    f.style = std::string(d.style);
    f.postScriptName = std::string(d.post_script_name);
    f.revision = d.revision;
    f.weight = d.weight;
    f.italic = d.italic;
    for (size_t i = 0; i + 1 < d.coverage.size(); i += 2)
        f.coverage.emplace_back(char32_t(d.coverage[i]), char32_t(d.coverage[i + 1]));
    return f;
}

FaceData face_data(const ui::FontFace& f)
{
    FaceData d;
    d.index = f.index;
    d.family = rust::String(f.family);
    d.style = rust::String(f.style);
    d.post_script_name = rust::String(f.postScriptName);
    d.revision = f.revision;
    d.weight = f.weight;
    d.italic = f.italic;
    for (const auto& r : f.coverage) {
        d.coverage.push_back(uint32_t(r.first));
        d.coverage.push_back(uint32_t(r.second));
    }
    return d;
}

} // namespace

// ---- FontMetrics ----
std::unique_ptr<FontMetrics> metrics_new(const FontData& font, double scale, bool hinted)
{
    return std::make_unique<FontMetrics>(spec(font), scale, hinted);
}
double metrics_pixel_size(const FontMetrics& m) { return m.pixelSize(); }
rust::Vec<double> metrics_values(const FontMetrics& m)
{
    rust::Vec<double> v;
    for (double d : {m.ascentF(), m.descentF(), m.leadingF(), m.underlinePosF(), m.lineWidthF(), m.strikeOutPosF()})
        v.push_back(d);
    return v;
}
double metrics_advance(const FontMetrics& m, rust::Str text) { return m.horizontalAdvanceF(std::string_view(text.data(), text.size())); }
rust::String metrics_family(const FontMetrics& m) { return rust::String(m.family()); }
bool metrics_fixed_pitch(const FontMetrics& m) { return m.fixedPitch(); }

// ---- TextLayout ----
std::unique_ptr<TextLayout> layout_new(rust::Str text, const FontData& font, double scale, bool hinted)
{
    return std::make_unique<TextLayout>(str(text), spec(font), scale, hinted);
}
void layout_set_text(TextLayout& l, rust::Str text) { l.setText(str(text)); }
rust::String layout_text(const TextLayout& l) { return rust::String(l.text()); }
void layout_set_font(TextLayout& l, const FontData& font) { l.setFont(spec(font)); }
void layout_set_scale(TextLayout& l, double scale, bool hinted) { l.setScale(scale, hinted); }
void layout_set_wrap(TextLayout& l, int32_t wrap) { l.setWrap(wrap == 1 ? TextLayout::Wrap::WordOrAnywhere : TextLayout::Wrap::None); }
void layout_set_tab_stop_distance(TextLayout& l, double d) { l.setTabStopDistance(d); }
void layout_set_letter_spacing(TextLayout& l, double e) { l.setLetterSpacing(e); }
void layout_set_formats(TextLayout& l, rust::Slice<const FormatData> formats)
{
    std::vector<ui::TextFormatRange> out;
    for (const auto& f : formats) {
        ui::TextFormatRange r;
        r.start = f.start;
        r.length = f.length;
        if (f.has_color)
            r.color = col(f.color);
        r.bold = f.bold;
        r.italic = f.italic;
        r.underline = f.underline;
        out.push_back(r);
    }
    l.setFormats(std::move(out));
}
void layout_set_default_color(TextLayout& l, uint32_t argb) { l.setDefaultColor(col(argb)); }
void layout_set_opaque_color_glyphs(TextLayout& l, bool o) { l.setOpaqueColorGlyphs(o); }
void layout_begin(TextLayout& l) { l.beginLayout(); }
int32_t layout_create_line(TextLayout& l, double width, double x, double y) { return l.createLine(width, ui::PointF{x, y}); }
void layout_end(TextLayout& l) { l.endLayout(); }
int32_t layout_line_count(const TextLayout& l) { return l.lineCount(); }
LineData layout_line_at(const TextLayout& l, int32_t index)
{
    LineData d{};
    if (index < 0 || index >= l.lineCount())
        return d;
    const auto& line = l.lineAt(index);
    d.text_start = line.textStart;
    d.text_length = line.textLength;
    d.natural_width = line.naturalTextWidth;
    d.width = line.width;
    d.x = line.position.x;
    d.y = line.position.y;
    d.ascent = line.ascent;
    d.descent = line.descent;
    return d;
}
int32_t layout_line_for_position(const TextLayout& l, size_t offset) { return l.lineForTextPosition(offset); }
double layout_maximum_width(const TextLayout& l) { return l.maximumWidth(); }
double layout_cursor_to_x(const TextLayout& l, int32_t line, size_t offset)
{
    return line >= 0 && line < l.lineCount() ? l.cursorToX(line, offset) : 0;
}
size_t layout_x_to_cursor(const TextLayout& l, int32_t line, double x)
{
    return line >= 0 && line < l.lineCount() ? l.xToCursor(line, x) : 0;
}
void layout_draw(TextLayout& l, Painter& p, double x, double y) { l.draw(p, ui::PointF{x, y}); }
FontData system_fixed_font() { return font_data(ui::systemFixedFont()); }

// ---- GlyphRenderer ----
std::unique_ptr<GlyphRenderer> glyphs_new(const FontData& font, double scale)
{
    return std::make_unique<GlyphRenderer>(spec(font), scale);
}
double glyphs_scale(const GlyphRenderer& g) { return g.scale(); }
void glyphs_draw(GlyphRenderer& g, Painter& p, uint32_t argb, double baseline, rust::Slice<const ClusterData> clusters,
                 double sx, double sy, double ox, double oy)
{
    std::vector<std::u32string> texts;
    texts.reserve(clusters.size());
    for (const auto& c : clusters)
        texts.push_back(utf32(rust::Str(c.text.data(), c.text.size())));
    std::vector<ui::GlyphCluster> list;
    list.reserve(clusters.size());
    size_t i = 0;
    for (const auto& c : clusters)
        list.push_back(ui::GlyphCluster{texts[i++], c.x});
    g.draw(p, col(argb), baseline, std::span<const ui::GlyphCluster>(list), ui::SizeF{sx, sy}, ui::PointF{ox, oy});
}
double glyphs_advance(GlyphRenderer& g, rust::Str cluster)
{
    std::u32string t = utf32(cluster);
    return g.advance(t);
}
size_t glyphs_cached(const GlyphRenderer& g) { return g.cachedClusters(); }
void glyphs_clear_cache(GlyphRenderer& g) { g.clearCache(); }
void fill_device_rect(Painter& p, int32_t x, int32_t y, int32_t w, int32_t h, uint32_t argb)
{
    ui::fillDeviceRect(p, ui::Rect{x, y, w, h}, col(argb));
}
rust::Vec<FamilyData> font_families()
{
    rust::Vec<FamilyData> out;
    for (const auto& f : ui::fontFamilies()) {
        FamilyData d;
        d.name = rust::String(f.name);
        d.fixed_pitch = f.fixedPitch;
        out.push_back(std::move(d));
    }
    return out;
}

// ---- font files ----
rust::Vec<FaceData> read_font_faces(rust::Str path)
{
    rust::Vec<FaceData> out;
    for (const auto& f : ui::readFontFaces(str(path)))
        out.push_back(face_data(f));
    return out;
}
int32_t default_font_face(rust::Slice<const FaceData> faces)
{
    std::vector<ui::FontFace> list;
    for (const auto& f : faces)
        list.push_back(face(f));
    return list.empty() ? -1 : ui::defaultFontFace(list);
}
rust::Vec<rust::String> installed_font_files(const FaceData& f)
{
    rust::Vec<rust::String> out;
    for (const auto& s : ui::installedFontFiles(face(f)))
        out.push_back(rust::String(s));
    return out;
}
std::unique_ptr<Bitmap> render_font_glyphs(rust::Str path, int32_t index, rust::Str text, double pixel_size, uint32_t argb)
{
    Bitmap b = ui::renderFontGlyphs(str(path), index, str(text), pixel_size, col(argb));
    if (b.isNull())
        return nullptr;
    return std::make_unique<Bitmap>(std::move(b));
}
std::unique_ptr<FontSample> sample_new(rust::Str path, int32_t index)
{
    auto s = std::make_unique<FontSample>(str(path), index);
    return s->isValid() ? std::move(s) : nullptr;
}
bool sample_is_valid(const FontSample& s) { return s.isValid(); }
rust::Vec<double> sample_measure(const FontSample& s, rust::Str text, double size)
{
    ui::SizeF z = s.measure(str(text), size);
    rust::Vec<double> v;
    v.push_back(z.width);
    v.push_back(z.height);
    return v;
}
void sample_draw(const FontSample& s, Painter& p, rust::Str text, double size, double x, double y, uint32_t argb)
{
    s.draw(p, str(text), size, ui::PointF{x, y}, col(argb));
}

void set_text_configuration_file(rust::Str path) { ui::setTextConfigurationFile(str(path)); }

} // namespace cutefish_rs_text
