//! Text: fonts, metrics, laying out and drawing paragraphs ([`TextLayout`]), a terminal's glyph
//! atlas ([`GlyphRenderer`]), and reading font files.
//!
//! All of it belongs to the application's thread.

use std::marker::PhantomData;

use cxx::UniquePtr;

use crate::{Bitmap, Color, Painter, Point, Rect, Size};

#[cxx::bridge(namespace = "cutefish_rs_text")]
pub(crate) mod ffi {
    struct FontData {
        family: String,
        point_size: f64,
        bold: bool,
        italic: bool,
    }
    struct FormatData {
        start: usize,
        length: usize,
        has_color: bool,
        color: u32,
        bold: bool,
        italic: bool,
        underline: bool,
    }
    struct LineData {
        text_start: usize,
        text_length: usize,
        natural_width: f64,
        width: f64,
        x: f64,
        y: f64,
        ascent: f64,
        descent: f64,
    }
    struct ClusterData {
        text: String,
        x: f64,
    }
    struct FamilyData {
        name: String,
        fixed_pitch: bool,
    }
    struct FaceData {
        index: i32,
        family: String,
        style: String,
        post_script_name: String,
        revision: i32,
        weight: i32,
        italic: bool,
        /// Inclusive ranges, flattened: first, last, first, last, ...
        coverage: Vec<u32>,
    }

    unsafe extern "C++" {
        include!("cutefish-toolkit/src/text_shim.h");

        #[namespace = "cutefish::ui"]
        type Painter = crate::painter::ffi::Painter;
        #[namespace = "cutefish::ui"]
        type Bitmap = crate::images::ffi::Bitmap;
        #[namespace = "cutefish::ui"]
        type FontMetrics;
        #[namespace = "cutefish::ui"]
        type TextLayout;
        #[namespace = "cutefish::ui"]
        type GlyphRenderer;
        #[namespace = "cutefish::ui"]
        type FontSample;

        fn metrics_new(font: &FontData, scale: f64, hinted: bool) -> UniquePtr<FontMetrics>;
        fn metrics_pixel_size(m: &FontMetrics) -> f64;
        fn metrics_values(m: &FontMetrics) -> Vec<f64>;
        fn metrics_advance(m: &FontMetrics, text: &str) -> f64;
        fn metrics_family(m: &FontMetrics) -> String;
        fn metrics_fixed_pitch(m: &FontMetrics) -> bool;

        fn layout_new(text: &str, font: &FontData, scale: f64, hinted: bool) -> UniquePtr<TextLayout>;
        fn layout_set_text(l: Pin<&mut TextLayout>, text: &str);
        fn layout_text(l: &TextLayout) -> String;
        fn layout_set_font(l: Pin<&mut TextLayout>, font: &FontData);
        fn layout_set_scale(l: Pin<&mut TextLayout>, scale: f64, hinted: bool);
        fn layout_set_wrap(l: Pin<&mut TextLayout>, wrap: i32);
        fn layout_set_tab_stop_distance(l: Pin<&mut TextLayout>, d: f64);
        fn layout_set_letter_spacing(l: Pin<&mut TextLayout>, ems: f64);
        fn layout_set_formats(l: Pin<&mut TextLayout>, formats: &[FormatData]);
        fn layout_set_default_color(l: Pin<&mut TextLayout>, argb: u32);
        fn layout_set_opaque_color_glyphs(l: Pin<&mut TextLayout>, opaque: bool);
        fn layout_begin(l: Pin<&mut TextLayout>);
        fn layout_create_line(l: Pin<&mut TextLayout>, width: f64, x: f64, y: f64) -> i32;
        fn layout_end(l: Pin<&mut TextLayout>);
        fn layout_line_count(l: &TextLayout) -> i32;
        fn layout_line_at(l: &TextLayout, index: i32) -> LineData;
        fn layout_line_for_position(l: &TextLayout, offset: usize) -> i32;
        fn layout_maximum_width(l: &TextLayout) -> f64;
        fn layout_cursor_to_x(l: &TextLayout, line: i32, offset: usize) -> f64;
        fn layout_x_to_cursor(l: &TextLayout, line: i32, x: f64) -> usize;
        fn layout_draw(l: Pin<&mut TextLayout>, p: Pin<&mut Painter>, x: f64, y: f64);
        fn system_fixed_font() -> FontData;

        fn glyphs_new(font: &FontData, scale: f64) -> UniquePtr<GlyphRenderer>;
        fn glyphs_scale(g: &GlyphRenderer) -> f64;
        #[allow(clippy::too_many_arguments)]
        fn glyphs_draw(
            g: Pin<&mut GlyphRenderer>,
            p: Pin<&mut Painter>,
            argb: u32,
            baseline: f64,
            clusters: &[ClusterData],
            stretch_x: f64,
            stretch_y: f64,
            origin_x: f64,
            origin_y: f64,
        );
        fn glyphs_advance(g: Pin<&mut GlyphRenderer>, cluster: &str) -> f64;
        fn glyphs_cached(g: &GlyphRenderer) -> usize;
        fn glyphs_clear_cache(g: Pin<&mut GlyphRenderer>);
        fn fill_device_rect(p: Pin<&mut Painter>, x: i32, y: i32, w: i32, h: i32, argb: u32);
        fn font_families() -> Vec<FamilyData>;

        fn read_font_faces(path: &str) -> Vec<FaceData>;
        fn default_font_face(faces: &[FaceData]) -> i32;
        fn installed_font_files(face: &FaceData) -> Vec<String>;
        fn render_font_glyphs(path: &str, index: i32, text: &str, pixel_size: f64, argb: u32) -> UniquePtr<Bitmap>;
        fn sample_new(path: &str, index: i32) -> UniquePtr<FontSample>;
        fn sample_is_valid(s: &FontSample) -> bool;
        fn sample_measure(s: &FontSample, text: &str, size: f64) -> Vec<f64>;
        fn sample_draw(s: &FontSample, p: Pin<&mut Painter>, text: &str, size: f64, x: f64, y: f64, argb: u32);

        fn set_text_configuration_file(path: &str);
    }
}

// ---------------------------------------------------------------------------------------------
// Fonts and metrics
// ---------------------------------------------------------------------------------------------

/// A family and a size in points (at 96 logical DPI), with kerning off.
#[derive(Clone, Debug, PartialEq)]
pub struct Font {
    pub family: String,
    pub point_size: f64,
    pub bold: bool,
    pub italic: bool,
}

impl Font {
    pub fn new(family: &str, point_size: f64) -> Font {
        Font { family: family.to_string(), point_size, bold: false, italic: false }
    }
    pub fn bold(mut self) -> Font {
        self.bold = true;
        self
    }
    pub fn italic(mut self) -> Font {
        self.italic = true;
        self
    }
    /// The system's fixed-pitch font, at the system font's point size.
    pub fn system_fixed() -> Font {
        Font::from_data(ffi::system_fixed_font())
    }

    fn data(&self) -> ffi::FontData {
        ffi::FontData {
            family: self.family.clone(),
            point_size: self.point_size,
            bold: self.bold,
            italic: self.italic,
        }
    }
    fn from_data(d: ffi::FontData) -> Font {
        Font { family: d.family, point_size: d.point_size, bold: d.bold, italic: d.italic }
    }
}

/// A font's metrics in a window of a scale, in logical pixels.
pub struct FontMetrics {
    inner: UniquePtr<ffi::FontMetrics>,
    values: Vec<f64>,
    _not_send: PhantomData<*const ()>,
}

impl FontMetrics {
    /// `scale` is the window's; `hinted_layout` whole pixels where metrics are hinted.
    pub fn new(font: &Font, scale: f64, hinted_layout: bool) -> FontMetrics {
        let inner = ffi::metrics_new(&font.data(), scale, hinted_layout);
        let values = ffi::metrics_values(&inner);
        FontMetrics { inner, values, _not_send: PhantomData }
    }
    /// The pixel size: whole pixels.
    pub fn pixel_size(&self) -> f64 {
        ffi::metrics_pixel_size(&self.inner)
    }
    pub fn ascent(&self) -> f64 {
        self.values[0]
    }
    pub fn descent(&self) -> f64 {
        self.values[1]
    }
    pub fn leading(&self) -> f64 {
        self.values[2]
    }
    /// `ascent + descent`.
    pub fn height(&self) -> f64 {
        self.values[0] + self.values[1]
    }
    pub fn line_spacing(&self) -> f64 {
        self.values[2] + self.values[0] + self.values[1]
    }
    pub fn underline_position(&self) -> f64 {
        self.values[3]
    }
    pub fn line_width(&self) -> f64 {
        self.values[4]
    }
    pub fn strike_out_position(&self) -> f64 {
        self.values[5]
    }
    pub fn overline_position(&self) -> f64 {
        self.values[0] + 1.0
    }
    pub fn horizontal_advance(&self, text: &str) -> f64 {
        ffi::metrics_advance(&self.inner, text)
    }
    /// The family matched.
    pub fn family(&self) -> String {
        ffi::metrics_family(&self.inner)
    }
    /// Whether the glyphs share one width.
    pub fn fixed_pitch(&self) -> bool {
        ffi::metrics_fixed_pitch(&self.inner)
    }
}

/// An installed font family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontFamily {
    pub name: String,
    pub fixed_pitch: bool,
}

/// The installed families, sorted without regard to case.
pub fn font_families() -> Vec<FontFamily> {
    ffi::font_families().into_iter().map(|f| FontFamily { name: f.name, fixed_pitch: f.fixed_pitch }).collect()
}

/// A fontconfig file read after the system's configuration in place of the user's, by the text
/// contexts made afterwards. Call it before [`App::new`](crate::App::new).
pub fn set_text_configuration_file(path: &str) {
    ffi::set_text_configuration_file(path);
}

// ---------------------------------------------------------------------------------------------
// TextLayout
// ---------------------------------------------------------------------------------------------

/// A run of a paragraph drawn differently. Offsets are UTF-8 bytes; where ranges overlap, the
/// later one wins.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextFormat {
    pub start: usize,
    pub length: usize,
    pub color: Option<Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextWrap {
    None = 0,
    /// At word boundaries, and anywhere within a word too long for a line.
    WordOrAnywhere = 1,
}

/// One line made by [`TextLayout::create_line`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutLine {
    pub text_start: usize,
    pub text_length: usize,
    /// Trailing spaces included.
    pub natural_width: f64,
    pub width: f64,
    pub position: Point,
    pub ascent: f64,
    pub descent: f64,
}

/// One paragraph laid out line by line, for a code editor: you make the lines, each with its own
/// width and position. Offsets are UTF-8 bytes.
pub struct TextLayout {
    pub(crate) inner: UniquePtr<ffi::TextLayout>,
    _not_send: PhantomData<*const ()>,
}

impl TextLayout {
    pub fn new(text: &str, font: &Font, scale: f64, hinted_layout: bool) -> TextLayout {
        TextLayout { inner: ffi::layout_new(text, &font.data(), scale, hinted_layout), _not_send: PhantomData }
    }
    fn p(&mut self) -> std::pin::Pin<&mut ffi::TextLayout> {
        self.inner.pin_mut()
    }
    pub fn set_text(&mut self, text: &str) {
        ffi::layout_set_text(self.p(), text);
    }
    pub fn text(&self) -> String {
        ffi::layout_text(&self.inner)
    }
    pub fn set_font(&mut self, font: &Font) {
        ffi::layout_set_font(self.p(), &font.data());
    }
    /// The window's scale, for advances and drawing.
    pub fn set_scale(&mut self, scale: f64, hinted_layout: bool) {
        ffi::layout_set_scale(self.p(), scale, hinted_layout);
    }
    pub fn set_wrap(&mut self, wrap: TextWrap) {
        ffi::layout_set_wrap(self.p(), wrap as i32);
    }
    /// Logical pixels between tab stops; 0 for eight spaces.
    pub fn set_tab_stop_distance(&mut self, distance: f64) {
        ffi::layout_set_tab_stop_distance(self.p(), distance);
    }
    /// Space added after each glyph, in ems of the font.
    pub fn set_letter_spacing(&mut self, ems: f64) {
        ffi::layout_set_letter_spacing(self.p(), ems);
    }
    pub fn set_formats(&mut self, formats: &[TextFormat]) {
        let list: Vec<ffi::FormatData> = formats
            .iter()
            .map(|f| ffi::FormatData {
                start: f.start,
                length: f.length,
                has_color: f.color.is_some(),
                color: f.color.map_or(0, |c| c.argb()),
                bold: f.bold,
                italic: f.italic,
                underline: f.underline,
            })
            .collect();
        ffi::layout_set_formats(self.p(), &list);
    }
    /// For text outside every coloured range.
    pub fn set_default_color(&mut self, color: Color) {
        ffi::layout_set_default_color(self.p(), color.argb());
    }
    /// Colour glyphs (emoji) at full opacity whatever the alpha of the text's colour.
    pub fn set_opaque_color_glyphs(&mut self, opaque: bool) {
        ffi::layout_set_opaque_color_glyphs(self.p(), opaque);
    }

    /// Starts a layout; earlier lines are dropped.
    pub fn begin_layout(&mut self) {
        ffi::layout_begin(self.p());
    }
    /// The next line, `width` wide, at `position`; `None` when the text is all laid out. An empty
    /// text has one empty line.
    pub fn create_line(&mut self, width: f64, position: Point) -> Option<usize> {
        let i = ffi::layout_create_line(self.p(), width, position.x, position.y);
        (i >= 0).then_some(i as usize)
    }
    pub fn end_layout(&mut self) {
        ffi::layout_end(self.p());
    }
    /// Lays the whole text out as lines `width` wide, `line_height` apart from `origin`. Returns
    /// the number of lines.
    pub fn layout_all(&mut self, width: f64, origin: Point, line_height: f64) -> usize {
        self.begin_layout();
        let mut y = origin.y;
        while self.create_line(width, Point::new(origin.x, y)).is_some() {
            y += line_height;
        }
        self.end_layout();
        self.line_count()
    }

    pub fn line_count(&self) -> usize {
        ffi::layout_line_count(&self.inner).max(0) as usize
    }
    pub fn line(&self, index: usize) -> Option<LayoutLine> {
        if index >= self.line_count() {
            return None;
        }
        let d = ffi::layout_line_at(&self.inner, index as i32);
        Some(LayoutLine {
            text_start: d.text_start,
            text_length: d.text_length,
            natural_width: d.natural_width,
            width: d.width,
            position: Point::new(d.x, d.y),
            ascent: d.ascent,
            descent: d.descent,
        })
    }
    /// The line holding the offset; the last line for the end.
    pub fn line_for_text_position(&self, offset: usize) -> usize {
        ffi::layout_line_for_position(&self.inner, offset).max(0) as usize
    }
    /// The widest line's natural width.
    pub fn maximum_width(&self) -> f64 {
        ffi::layout_maximum_width(&self.inner)
    }
    /// Where the caret goes before the offset, in the layout's coordinates.
    pub fn cursor_to_x(&self, line: usize, offset: usize) -> f64 {
        ffi::layout_cursor_to_x(&self.inner, line as i32, offset)
    }
    /// The cluster boundary nearest to `x` on the line.
    pub fn x_to_cursor(&self, line: usize, x: f64) -> usize {
        ffi::layout_x_to_cursor(&self.inner, line as i32, x)
    }
    /// Every line at its position, `origin` added.
    pub fn draw(&mut self, painter: &mut Painter, origin: Point) {
        ffi::layout_draw(self.inner.pin_mut(), painter.raw(), origin.x, origin.y);
    }
}

// ---------------------------------------------------------------------------------------------
// GlyphRenderer
// ---------------------------------------------------------------------------------------------

/// One cluster of a cell grid: its text and the device x of its origin.
#[derive(Clone, Debug, PartialEq)]
pub struct GlyphCluster {
    pub text: String,
    pub x: f64,
}

/// Draws clusters at given device positions, as a terminal's glyph atlas does: each cluster
/// shaped on its own, its origin and baseline on whole device pixels. Shaped clusters are cached
/// for the renderer's life.
pub struct GlyphRenderer {
    inner: UniquePtr<ffi::GlyphRenderer>,
    _not_send: PhantomData<*const ()>,
}

impl GlyphRenderer {
    pub fn new(font: &Font, scale: f64) -> GlyphRenderer {
        GlyphRenderer { inner: ffi::glyphs_new(&font.data(), scale), _not_send: PhantomData }
    }
    pub fn scale(&self) -> f64 {
        ffi::glyphs_scale(&self.inner)
    }
    /// Every cluster in the colour on the baseline (device pixels from the painter's origin, as
    /// are the x positions).
    pub fn draw(&mut self, painter: &mut Painter, color: Color, baseline: f64, clusters: &[GlyphCluster]) {
        self.draw_stretched(painter, color, baseline, clusters, Size { width: 1.0, height: 1.0 }, Point::default());
    }
    /// As [`draw`](Self::draw), scaled by `stretch` about `stretch_origin` (device pixels), as for
    /// double-width and double-height lines.
    pub fn draw_stretched(
        &mut self,
        painter: &mut Painter,
        color: Color,
        baseline: f64,
        clusters: &[GlyphCluster],
        stretch: Size,
        stretch_origin: Point,
    ) {
        let list: Vec<ffi::ClusterData> =
            clusters.iter().map(|c| ffi::ClusterData { text: c.text.clone(), x: c.x }).collect();
        ffi::glyphs_draw(
            self.inner.pin_mut(),
            painter.raw(),
            color.argb(),
            baseline,
            &list,
            stretch.width,
            stretch.height,
            stretch_origin.x,
            stretch_origin.y,
        );
    }
    /// The natural advance of a cluster in device pixels.
    pub fn advance(&mut self, cluster: &str) -> f64 {
        ffi::glyphs_advance(self.inner.pin_mut(), cluster)
    }
    pub fn cached_clusters(&self) -> usize {
        ffi::glyphs_cached(&self.inner)
    }
    pub fn clear_cache(&mut self) {
        ffi::glyphs_clear_cache(self.inner.pin_mut());
    }
}

/// A rect of whole device pixels from the painter's origin, filled without antialiasing. Cheap
/// enough for thousands a frame.
pub fn fill_device_rect(painter: &mut Painter, rect: Rect, color: Color) {
    ffi::fill_device_rect(
        painter.raw(),
        rect.x as i32,
        rect.y as i32,
        rect.width as i32,
        rect.height as i32,
        color.argb(),
    );
}

// ---------------------------------------------------------------------------------------------
// Font files
// ---------------------------------------------------------------------------------------------

/// One face of a font file.
#[derive(Clone, Debug)]
pub struct FontFace {
    /// What [`FontSample::new`] loads.
    pub index: i32,
    pub family: String,
    pub style: String,
    pub post_script_name: String,
    /// The head table's revision in 16.16 fixed point.
    pub revision: i32,
    /// 100 to 900.
    pub weight: i32,
    pub italic: bool,
    /// The characters with a glyph: inclusive ranges, ascending.
    pub coverage: Vec<(char, char)>,
}

fn range_bounds(r: u32, default: char) -> char {
    char::from_u32(r).unwrap_or(default)
}

impl FontFace {
    fn from_data(d: ffi::FaceData) -> FontFace {
        let coverage = d
            .coverage
            .chunks_exact(2)
            .map(|p| (range_bounds(p[0], '\u{0}'), range_bounds(p[1], '\u{10FFFF}')))
            .collect();
        FontFace {
            index: d.index,
            family: d.family,
            style: d.style,
            post_script_name: d.post_script_name,
            revision: d.revision,
            weight: d.weight,
            italic: d.italic,
            coverage,
        }
    }
    fn data(&self) -> ffi::FaceData {
        ffi::FaceData {
            index: self.index,
            family: self.family.clone(),
            style: self.style.clone(),
            post_script_name: self.post_script_name.clone(),
            revision: self.revision,
            weight: self.weight,
            italic: self.italic,
            coverage: self.coverage.iter().flat_map(|&(a, b)| [a as u32, b as u32]).collect(),
        }
    }

    pub fn covers(&self, c: char) -> bool {
        self.coverage.binary_search_by(|&(a, b)| {
            if c < a {
                std::cmp::Ordering::Greater
            } else if c > b {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
    }
    /// Every character of the text has a glyph.
    pub fn covers_text(&self, text: &str) -> bool {
        text.chars().all(|c| self.covers(c))
    }
    /// The first `count` characters with a glyph from `first` to `last`.
    pub fn characters(&self, first: char, last: char, count: usize) -> String {
        (first..=last).filter(|&c| self.covers(c)).take(count).collect()
    }

    /// The installed files that hold the face, by its PostScript name and revision. The font
    /// directories are read anew.
    pub fn installed_files(&self) -> Vec<String> {
        ffi::installed_font_files(&self.data())
    }
}

/// The faces of a TrueType or OpenType font or collection, in the file's order; a variable font
/// gives its named instances. Empty for any other file.
pub fn read_font_faces(path: &str) -> Vec<FontFace> {
    ffi::read_font_faces(path).into_iter().map(FontFace::from_data).collect()
}

/// The index in `faces` of the one a viewer shows first: the upright one nearest to the regular
/// weight.
pub fn default_font_face(faces: &[FontFace]) -> Option<usize> {
    let data: Vec<ffi::FaceData> = faces.iter().map(FontFace::data).collect();
    let i = ffi::default_font_face(&data);
    (i >= 0 && (i as usize) < faces.len()).then_some(i as usize)
}

/// The characters drawn at a pixel size in a colour, as a bitmap; `None` when the file or face
/// cannot be read.
pub fn render_font_glyphs(path: &str, face_index: i32, text: &str, pixel_size: f64, color: Color) -> Option<Bitmap> {
    Bitmap::wrap(ffi::render_font_glyphs(path, face_index, text, pixel_size, color.argb()))
}

/// A face of a font file, loaded to measure and draw lines with.
pub struct FontSample {
    inner: UniquePtr<ffi::FontSample>,
    _not_send: PhantomData<*const ()>,
}

impl FontSample {
    /// `face_index` is a [`FontFace`]'s; `None` when the file cannot be loaded.
    pub fn new(path: &str, face_index: i32) -> Option<FontSample> {
        let inner = ffi::sample_new(path, face_index);
        (!inner.is_null() && ffi::sample_is_valid(&inner)).then_some(FontSample { inner, _not_send: PhantomData })
    }
    /// One line of the text at a logical pixel size: its advance and the face's line height.
    pub fn measure(&self, text: &str, size: f64) -> Size {
        let v = ffi::sample_measure(&self.inner, text, size);
        Size { width: v.first().copied().unwrap_or(0.0), height: v.get(1).copied().unwrap_or(0.0) }
    }
    /// The line's top left at `position`.
    pub fn draw(&self, painter: &mut Painter, text: &str, size: f64, position: Point, color: Color) {
        ffi::sample_draw(&self.inner, painter.raw(), text, size, position.x, position.y, color.argb());
    }
}
