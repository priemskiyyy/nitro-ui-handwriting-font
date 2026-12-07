//! Traced boxes become a font: their outlines go into a UFO, the font source format type designers use, with norad,
//! and fontc compiles it into an OpenType font, as it compiles Google Fonts' sources.

use std::path::Path;

use kurbo::{BezPath, PathEl, Point, Rect, Shape};
use norad::fontinfo::NonNegativeIntegerOrFloat;
use norad::{Codepoints, Contour, ContourPoint, Glyph, PointType};

use crate::template;

pub const UNITS_PER_EM: f64 = 1000.0;
/// Capital letters written from the baseline to the cap line come out this tall, and everything else by the same
/// scale, so lowercase letters stay smaller than capitals and descenders hang below the baseline.
pub const CAP_HEIGHT: f64 = 700.0;
const UNITS_PER_MILLIMETRE: f64 = CAP_HEIGHT / (template::BASELINE - template::CAP_LINE);
/// The space each side of a letter's ink: a little under a millimetre of the box.
const SIDE_BEARING: f64 = 45.0;
/// The space's width, as a share of a lowercase letter's typical advance.
const SPACE_SHARE: f64 = 0.55;

/// A traced character, ready to go into the font.
pub struct TracedGlyph {
    pub character: char,
    /// Closed outlines in millimetres from the box's top left, y pointing down.
    pub outlines: Vec<BezPath>,
}

/// Why a font couldn't be built.
#[derive(Debug)]
pub enum FontError {
    /// No box had ink in it.
    NoGlyphs,
    /// The UFO couldn't be written to the work directory.
    Source(String),
    /// fontc refused the source.
    Compile(String),
}

/// Compiles `glyphs` into a font named `family`, writing its UFO source into `work_directory` on the way.
pub fn build(glyphs: &[&TracedGlyph], family: &str, work_directory: &Path) -> Result<Vec<u8>, FontError> {
    let mut font = norad::Font::new();
    describe(&mut font.font_info, family);
    let layer = font.default_layer_mut();
    layer.insert_glyph(notdef());
    let mut lowercase_widths = Vec::new();
    for traced in glyphs {
        let Some(glyph) = glyph(traced) else {
            continue;
        };
        if traced.character.is_lowercase() {
            lowercase_widths.push(glyph.width);
        }
        layer.insert_glyph(glyph);
    }
    if layer.len() == 1 {
        return Err(FontError::NoGlyphs);
    }
    layer.insert_glyph(space(&mut lowercase_widths));
    let source = work_directory.join("Handwriting.ufo");
    // A UFO from an earlier font would leave glyphs behind that this one doesn't have.
    if source.exists() {
        std::fs::remove_dir_all(&source).map_err(|error| FontError::Source(error.to_string()))?;
    }
    font.save(&source)
        .map_err(|error| FontError::Source(error.to_string()))?;
    let ir_source = ufo2fontir::source::DesignSpaceIrSource::new(&source, None)
        .map_err(|error| FontError::Compile(error.to_string()))?;
    fontc::generate_font(Box::new(ir_source), fontc::Options::default())
        .map_err(|error| FontError::Compile(error.to_string()))
}

fn describe(info: &mut norad::FontInfo, family: &str) {
    info.family_name = Some(family.to_owned());
    info.style_name = Some("Regular".to_owned());
    info.postscript_font_name = Some(format!("{}-Regular", postscript_family(family)));
    info.units_per_em = NonNegativeIntegerOrFloat::new(UNITS_PER_EM);
    info.cap_height = Some(CAP_HEIGHT);
    info.x_height = Some((template::BASELINE - template::X_HEIGHT_LINE) * UNITS_PER_MILLIMETRE);
    // The box's top and bottom: no ink can reach past them, so no platform clips a letter.
    info.ascender = Some((template::BASELINE * UNITS_PER_MILLIMETRE).round());
    info.descender = Some(-((template::CELL_HEIGHT - template::BASELINE) * UNITS_PER_MILLIMETRE).round());
    info.version_major = Some(1);
    info.version_minor = Some(0);
    // fontc marks a font preview-and-print only unless told otherwise, and handwriting is its writer's own to embed.
    info.open_type_os2_type = Some(vec![]);
}

/// The family name as PostScript allows it: printable ASCII without spaces or brackets. A name in another script
/// keeps none of its letters, so it becomes "Handwriting".
fn postscript_family(family: &str) -> String {
    let kept: String = family
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '-' || *character == '_')
        .take(50)
        .collect();
    if kept.is_empty() {
        return "Handwriting".to_owned();
    }
    kept
}

/// The glyph for a traced character, or nothing if its box was empty.
fn glyph(traced: &TracedGlyph) -> Option<Glyph> {
    let ink = traced
        .outlines
        .iter()
        .map(Shape::bounding_box)
        .reduce(|all, next| all.union(next))?;
    let mut glyph = Glyph::new(&glyph_name(traced.character));
    glyph.codepoints = Codepoints::new(codepoints(traced.character));
    let to_font = |point: Point| {
        Point::new(
            (point.x - ink.x0) * UNITS_PER_MILLIMETRE + SIDE_BEARING,
            (template::BASELINE - point.y) * UNITS_PER_MILLIMETRE,
        )
    };
    let outlines: Vec<BezPath> = traced
        .outlines
        .iter()
        .map(|outline| {
            BezPath::from_vec(
                outline
                    .elements()
                    .iter()
                    .map(|element| map_element(*element, to_font))
                    .collect(),
            )
        })
        .collect();
    glyph.contours = wind(&outlines).iter().map(contour).collect();
    glyph.width = (ink.width() * UNITS_PER_MILLIMETRE + 2.0 * SIDE_BEARING).round();
    Some(glyph)
}

fn map_element(element: PathEl, map: impl Fn(Point) -> Point) -> PathEl {
    match element {
        PathEl::MoveTo(to) => PathEl::MoveTo(map(to)),
        PathEl::LineTo(to) => PathEl::LineTo(map(to)),
        PathEl::QuadTo(control, to) => PathEl::QuadTo(map(control), map(to)),
        PathEl::CurveTo(first, second, to) => PathEl::CurveTo(map(first), map(second), map(to)),
        PathEl::ClosePath => PathEl::ClosePath,
    }
}

/// The outlines turned the way a UFO wants them, in font units with y pointing up: counter-clockwise around ink, and
/// clockwise around the holes in it, such as the inside of an o. fontc turns them all around for TrueType. An outline is
/// a hole when an odd number of the others surround it.
fn wind(outlines: &[BezPath]) -> Vec<BezPath> {
    outlines
        .iter()
        .enumerate()
        .map(|(index, outline)| {
            let inside = start(outline);
            let depth = outlines
                .iter()
                .enumerate()
                .filter(|(other, surrounding)| *other != index && surrounding.winding(inside) != 0)
                .count();
            let is_hole = depth % 2 == 1;
            let is_counter_clockwise = outline.area() > 0.0;
            if is_hole == is_counter_clockwise {
                return outline.reverse_subpaths();
            }
            outline.clone()
        })
        .collect()
}

fn start(outline: &BezPath) -> Point {
    match outline.elements().first() {
        Some(PathEl::MoveTo(point)) => *point,
        _ => Point::ZERO,
    }
}

/// A closed outline as a UFO contour: each segment's off-curve points, then the on-curve point it ends at. A last
/// segment that doesn't return to the start leaves a straight line back to it, which starts the contour.
fn contour(outline: &BezPath) -> Contour {
    let first = start(outline);
    let mut points = Vec::new();
    let mut last = first;
    for element in outline.elements() {
        match *element {
            PathEl::MoveTo(_) | PathEl::ClosePath => {}
            PathEl::LineTo(to) => {
                points.push(on_curve(to, PointType::Line));
                last = to;
            }
            PathEl::QuadTo(control, to) => {
                points.push(off_curve(control));
                points.push(on_curve(to, PointType::QCurve));
                last = to;
            }
            PathEl::CurveTo(first_control, second_control, to) => {
                points.push(off_curve(first_control));
                points.push(off_curve(second_control));
                points.push(on_curve(to, PointType::Curve));
                last = to;
            }
        }
    }
    if last.distance(first) > 1e-6 {
        points.insert(0, on_curve(first, PointType::Line));
    }
    Contour::new(points, None)
}

fn on_curve(point: Point, kind: PointType) -> ContourPoint {
    ContourPoint::new(point.x, point.y, kind, false, None, None)
}

fn off_curve(point: Point) -> ContourPoint {
    ContourPoint::new(point.x, point.y, PointType::OffCurve, false, None, None)
}

/// The glyph a font shows for a character it lacks: an empty box, as wide as a capital is tall, give or take.
fn notdef() -> Glyph {
    let mut glyph = Glyph::new(".notdef");
    let outer = Rect::new(50.0, 0.0, 450.0, CAP_HEIGHT);
    let inner = outer.inset(-50.0);
    glyph.contours = wind(&[outer.to_path(0.1), inner.to_path(0.1)])
        .iter()
        .map(contour)
        .collect();
    glyph.width = 500.0;
    glyph
}

fn space(lowercase_widths: &mut [f64]) -> Glyph {
    let mut glyph = Glyph::new("space");
    glyph.codepoints = Codepoints::new([' ', '\u{a0}']);
    lowercase_widths.sort_by(f64::total_cmp);
    let typical = lowercase_widths
        .get(lowercase_widths.len() / 2)
        .copied()
        .unwrap_or(500.0);
    glyph.width = (typical * SPACE_SHARE).round();
    glyph
}

/// The characters a glyph stands for. Phones type curly quotes by default, so the straight ones written on the
/// template stand for them too.
fn codepoints(character: char) -> Vec<char> {
    match character {
        '\'' => vec!['\'', '\u{2018}', '\u{2019}'],
        '"' => vec!['"', '\u{201c}', '\u{201d}'],
        '-' => vec!['-', '\u{2010}', '\u{2011}'],
        other => vec![other],
    }
}

/// Glyph names from the Adobe Glyph List, which fontc writes into the font's post table.
fn glyph_name(character: char) -> String {
    let name = match character {
        '.' => "period",
        ',' => "comma",
        '!' => "exclam",
        '?' => "question",
        '\'' => "quotesingle",
        '"' => "quotedbl",
        '-' => "hyphen",
        '(' => "parenleft",
        ')' => "parenright",
        '&' => "ampersand",
        '@' => "at",
        ':' => "colon",
        ';' => "semicolon",
        '0' => "zero",
        '1' => "one",
        '2' => "two",
        '3' => "three",
        '4' => "four",
        '5' => "five",
        '6' => "six",
        '7' => "seven",
        '8' => "eight",
        '9' => "nine",
        letter => return letter.to_string(),
    };
    name.to_owned()
}
