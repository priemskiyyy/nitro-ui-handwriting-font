//! Photos of a filled-in template, made without a pen or a camera: the template drawn as it prints, each box written in
//! a handwriting font (Patrick Hand, under the OFL, for the tests), then seen the way a phone sees a page on a table,
//! turned a little, in perspective, unevenly lit, slightly blurred and with sensor noise.

#![allow(dead_code, reason = "the tests and the example each use some of this")]

use std::sync::OnceLock;

use handwriting_core::{
    HandwritingLayout, handwriting_character, handwriting_character_count, handwriting_template_layout,
};
use image::{Rgba, RgbaImage};
use imageproc::geometric_transformations::{Border, Interpolation, Projection, warp_into};
use skrifa::MetadataProvider;
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::prelude::{FontRef, LocationRef, Size};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

/// Patrick Hand, by Patrick Wagesreiter, under the SIL Open Font License, which `tests/fonts/OFL.txt` has.
pub const HANDWRITING: &[u8] = include_bytes!("../fonts/PatrickHand-Regular.ttf");

/// How finely the page is drawn before it's photographed.
const PAGE_PIXELS_PER_MILLIMETRE: f32 = 8.0;
/// A 12-megapixel photo, upright, as a phone takes it.
pub const PHOTO_WIDTH: u32 = 3024;
pub const PHOTO_HEIGHT: u32 = 4032;
/// How far writing keeps from a box's edges, which the scanner leaves out with the printed border.
const BOX_MARGIN: f64 = 1.5;

/// How a page is photographed: where it lies, on what, written with which pen, in which light.
pub struct Scene {
    /// Where the page's corners land in the photo, clockwise from the top left.
    pub corners: [(f32, f32); 4],
    pub table: [u8; 3],
    pub ink: [u8; 3],
    /// How much darker the bottom right is than the top left, where the window is.
    pub shade: f32,
    /// What the light does to red, green and blue.
    pub tint: [f32; 3],
}

/// The tests' photo: on a wooden table in warm indoor light, turned a degree or two and nearer the camera at the bottom,
/// written with a navy pen.
pub const WOODEN_TABLE: Scene = Scene {
    corners: [(330.0, 420.0), (2700.0, 350.0), (2850.0, 3760.0), (200.0, 3690.0)],
    table: [92, 74, 58],
    ink: [28, 30, 48],
    shade: 0.3,
    tint: [1.0, 0.94, 0.82],
};

/// A photo as RGBA pixels, row after row.
pub struct Photo {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// A photo of the template with every box written in.
pub fn filled_photo() -> &'static Photo {
    static PHOTO: OnceLock<Photo> = OnceLock::new();
    PHOTO.get_or_init(|| photo_in(HANDWRITING, &WOODEN_TABLE))
}

/// A photo of the template with only the boxes `is_written` picks written in.
pub fn partly_filled_photo(is_written: impl Fn(char) -> bool) -> Photo {
    let handwriting = FontRef::new(HANDWRITING).expect("Patrick Hand");
    photograph(&draw_page(&handwriting, WOODEN_TABLE.ink, is_written), &WOODEN_TABLE)
}

/// A photo of the template with every box written in `handwriting`, a font file's bytes, taken in `scene`.
pub fn photo_in(handwriting: &[u8], scene: &Scene) -> Photo {
    let handwriting = FontRef::new(handwriting).expect("a font");
    photograph(&draw_page(&handwriting, scene.ink, |_| true), scene)
}

/// The characters the template has boxes for, in order.
pub fn characters() -> Vec<char> {
    (0..handwriting_character_count())
        .map(|index| char::from_u32(handwriting_character(index)).expect("a character"))
        .collect()
}

fn draw_page(handwriting: &FontRef, ink: [u8; 3], is_written: impl Fn(char) -> bool) -> Pixmap {
    let layout = handwriting_template_layout();
    let scale = PAGE_PIXELS_PER_MILLIMETRE;
    let mut page = Pixmap::new(pixels(layout.page_width), pixels(layout.page_height)).expect("a page");
    page.fill(Color::WHITE);
    let mut black = Paint::default();
    black.set_color(Color::BLACK);
    let markers = [
        (layout.marker_inset, layout.marker_inset),
        (
            layout.page_width - layout.marker_inset - layout.marker_size,
            layout.marker_inset,
        ),
        (
            layout.page_width - layout.marker_inset - layout.marker_size,
            layout.page_height - layout.marker_inset - layout.marker_size,
        ),
        (
            layout.marker_inset,
            layout.page_height - layout.marker_inset - layout.marker_size,
        ),
    ];
    for (left, top) in markers {
        let square =
            Rect::from_xywh(mm(left), mm(top), mm(layout.marker_size), mm(layout.marker_size)).expect("a square");
        page.fill_rect(square, &black, Transform::from_scale(scale, scale), None);
    }
    let printed = FontRef::new(HANDWRITING).expect("Patrick Hand");
    let size = hand_size(handwriting, &layout);
    for (index, character) in characters().into_iter().enumerate() {
        let (left, top) = cell_origin(&layout, index);
        draw_guides(&mut page, &layout, left, top, character, &printed);
        if is_written(character) {
            write(&mut page, (handwriting, size), ink, character, &layout, (left, top));
        }
    }
    page
}

fn cell_origin(layout: &HandwritingLayout, index: usize) -> (f64, f64) {
    let column = index % layout.columns;
    let row = index / layout.columns;
    #[allow(clippy::cast_precision_loss, reason = "a column or row is a small number")]
    (
        layout.grid_left + column as f64 * layout.cell_width,
        layout.grid_top + row as f64 * layout.cell_height,
    )
}

fn draw_guides(page: &mut Pixmap, layout: &HandwritingLayout, left: f64, top: f64, character: char, font: &FontRef) {
    let mut blue = Paint::default();
    blue.set_color_rgba8(158, 204, 255, 255);
    blue.anti_alias = true;
    let transform = Transform::from_scale(PAGE_PIXELS_PER_MILLIMETRE, PAGE_PIXELS_PER_MILLIMETRE);
    let stroke = Stroke {
        width: 0.25,
        ..Stroke::default()
    };
    let border = Rect::from_xywh(mm(left), mm(top), mm(layout.cell_width), mm(layout.cell_height)).expect("a box");
    page.stroke_path(&PathBuilder::from_rect(border), &blue, &stroke, transform, None);
    for line in [layout.cap_line, layout.x_height_line, layout.baseline] {
        let mut path = PathBuilder::new();
        path.move_to(mm(left), mm(top + line));
        path.line_to(mm(left + layout.cell_width), mm(top + line));
        page.stroke_path(&path.finish().expect("a line"), &blue, &stroke, transform, None);
    }
    draw_glyph(page, font, character, &blue, (left + 1.2, top + 4.2), (3.0, 1.0));
}

/// The edges of a glyph's outline, in font units.
struct Bounds {
    x_min: f64,
    y_min: f64,
    x_max: f64,
    y_max: f64,
}

/// The bounds of `character`'s outline.
fn bounds(font: &FontRef, character: char) -> Bounds {
    let glyph_id = font.charmap().map(character).expect("the font has every character");
    let bounds = font
        .glyph_metrics(Size::unscaled(), LocationRef::default())
        .bounds(glyph_id)
        .expect("the glyph has an outline");
    Bounds {
        x_min: f64::from(bounds.x_min),
        y_min: f64::from(bounds.y_min),
        x_max: f64::from(bounds.x_max),
        y_max: f64::from(bounds.y_max),
    }
}

/// How big `font` is written, in millimetres to a font unit: capitals from the baseline up to the cap line, the way the
/// template asks, unless a letter would then reach past the top of its box. Then the whole alphabet is written smaller.
fn hand_size(font: &FontRef, layout: &HandwritingLayout) -> f64 {
    let metrics = font.metrics(Size::unscaled(), LocationRef::default());
    // Some fonts don't say how tall their capitals are: then H's top is the cap height.
    let cap_height = metrics.cap_height.map_or_else(|| bounds(font, 'H').y_max, f64::from);
    let natural = (layout.baseline - layout.cap_line) / cap_height;
    let fit = characters()
        .into_iter()
        .map(|character| (layout.baseline - BOX_MARGIN) / (bounds(font, character).y_max * natural))
        // A letter below the baseline (a comma, say) doesn't limit the size.
        .filter(|fit| *fit > 0.0)
        .fold(1.0, f64::min);
    natural * fit
}

/// Writes `character` in its box at `size` millimetres to a font unit, standing on the baseline, in the middle. As a
/// person would, a letter too wide for the box is written narrower, and a tail too long for it shorter.
fn write(
    page: &mut Pixmap,
    (font, size): (&FontRef, f64),
    ink: [u8; 3],
    character: char,
    layout: &HandwritingLayout,
    (left, top): (f64, f64),
) {
    let mut paint = Paint::default();
    paint.set_color_rgba8(ink[0], ink[1], ink[2], 255);
    paint.anti_alias = true;
    let bounds = bounds(font, character);
    let room = layout.cell_width - 2.0 * BOX_MARGIN;
    let millimetres_per_unit = size * (room / ((bounds.x_max - bounds.x_min) * size)).min(1.0);
    let start = left + (layout.cell_width - (bounds.x_max + bounds.x_min) * millimetres_per_unit) / 2.0;
    let below = layout.cell_height - layout.baseline - BOX_MARGIN;
    let tail = if bounds.y_min < 0.0 {
        (below / (-bounds.y_min * millimetres_per_unit)).min(1.0)
    } else {
        1.0
    };
    let em = millimetres_per_unit * f64::from(font.metrics(Size::unscaled(), LocationRef::default()).units_per_em);
    draw_glyph(
        page,
        font,
        character,
        &paint,
        (start, top + layout.baseline),
        (mm(em), mm(tail)),
    );
}

/// Draws `character` with its baseline starting at `origin`, in millimetres, `em` millimetres to the font's em, with
/// what's below the baseline squashed to `tail` of its depth.
fn draw_glyph(
    page: &mut Pixmap,
    font: &FontRef,
    character: char,
    paint: &Paint,
    origin: (f64, f64),
    (em, tail): (f32, f32),
) {
    let glyph_id = font.charmap().map(character).expect("the font has every character");
    let outline = font.outline_glyphs().get(glyph_id).expect("an outline");
    let mut pen = SkiaPen {
        path: PathBuilder::new(),
        tail,
    };
    outline
        .draw(
            DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
            &mut pen,
        )
        .expect("drawn");
    let Some(path) = pen.path.finish() else {
        return;
    };
    let units_per_em = f32::from(font.metrics(Size::unscaled(), LocationRef::default()).units_per_em);
    let scale = em / units_per_em * PAGE_PIXELS_PER_MILLIMETRE;
    let transform = Transform::from_row(
        scale,
        0.0,
        0.0,
        -scale,
        mm(origin.0) * PAGE_PIXELS_PER_MILLIMETRE,
        mm(origin.1) * PAGE_PIXELS_PER_MILLIMETRE,
    );
    page.fill_path(&path, paint, FillRule::Winding, transform, None);
}

/// A line with every kind of character the template has, to see a font at a glance.
pub const PANGRAM: &str = "The quick brown fox jumps over the lazy dog! (42) & @you; ok?";

/// Sets `text` on `pixmap` in a font the scanner made, 64 pixels to the em, its baseline `baseline` pixels down.
pub fn set_line(pixmap: &mut Pixmap, font_bytes: &[u8], text: &str, baseline: f32) {
    let font = FontRef::new(font_bytes).expect("the font parses");
    let scale = 64.0 / f32::from(font.metrics(Size::unscaled(), LocationRef::default()).units_per_em);
    let mut paint = Paint::default();
    paint.set_color(Color::BLACK);
    paint.anti_alias = true;
    let metrics = font.glyph_metrics(Size::unscaled(), LocationRef::default());
    let mut x = 10.0;
    for character in text.chars() {
        let glyph_id = font.charmap().map(character).unwrap_or_default();
        let mut pen = SkiaPen {
            path: PathBuilder::new(),
            tail: 1.0,
        };
        if let Some(outline) = font.outline_glyphs().get(glyph_id) {
            outline
                .draw(
                    DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
                    &mut pen,
                )
                .expect("drawn");
        }
        if let Some(path) = pen.path.finish() {
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::from_row(scale, 0.0, 0.0, -scale, x, baseline),
                None,
            );
        }
        x += metrics.advance_width(glyph_id).unwrap_or(0.0) * scale;
    }
}

/// Draws an outline into a path, with what's below the baseline squashed to `tail` of its depth.
struct SkiaPen {
    path: PathBuilder,
    tail: f32,
}

impl SkiaPen {
    fn squashed(&self, y: f32) -> f32 {
        if y < 0.0 { y * self.tail } else { y }
    }
}

impl OutlinePen for SkiaPen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(x, self.squashed(y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(x, self.squashed(y));
    }
    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.path.quad_to(cx0, self.squashed(cy0), x, self.squashed(y));
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let (cy0, cy1, y) = (self.squashed(cy0), self.squashed(cy1), self.squashed(y));
        self.path.cubic_to(cx0, cy0, cx1, cy1, x, y);
    }
    fn close(&mut self) {
        self.path.close();
    }
}

/// The page as a phone sees it on a table.
fn photograph(page: &Pixmap, scene: &Scene) -> Photo {
    let page = RgbaImage::from_raw(page.width(), page.height(), page.data().to_vec()).expect("a page image");
    #[allow(clippy::cast_precision_loss, reason = "a page is a few thousand pixels a side")]
    let (width, height) = (page.width() as f32, page.height() as f32);
    let corners = [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)];
    let projection = Projection::from_control_points(corners, scene.corners).expect("a projection");
    let mut photo = RgbaImage::new(PHOTO_WIDTH, PHOTO_HEIGHT);
    warp_into(
        &page,
        projection,
        Interpolation::Bilinear,
        Border::Constant(Rgba([scene.table[0], scene.table[1], scene.table[2], 255])),
        &mut photo,
    );
    let mut photo = imageproc::filter::gaussian_blur_f32(&photo, 1.1);
    let mut noise = 0x2545_f491_u32;
    for (x, y, pixel) in photo.enumerate_pixels_mut() {
        #[allow(clippy::cast_precision_loss, reason = "a photo's coordinates are a few thousand")]
        let light = 1.0 - scene.shade * (x as f32 / PHOTO_WIDTH as f32 * 0.4 + y as f32 / PHOTO_HEIGHT as f32 * 0.6);
        let tint = scene.tint;
        for channel in 0..3 {
            noise ^= noise << 13;
            noise ^= noise >> 17;
            noise ^= noise << 5;
            let grain = f32::from(u8::try_from(noise % 13).expect("below 13")) - 6.0;
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "the value is clamped to a byte's range first"
            )]
            let value = (f32::from(pixel[channel]) * light * tint[channel] + grain).clamp(0.0, 255.0) as u8;
            pixel[channel] = value;
        }
    }
    Photo {
        width: photo.width(),
        height: photo.height(),
        rgba: photo.into_raw(),
    }
}

#[allow(clippy::cast_possible_truncation, reason = "a page's millimetres fit f32")]
fn mm(millimetres: f64) -> f32 {
    millimetres as f32
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a page is a few thousand pixels a side, never negative"
)]
fn pixels(millimetres: f64) -> u32 {
    (millimetres * f64::from(PAGE_PIXELS_PER_MILLIMETRE)).round() as u32
}
