//! One box of the template: cut out of the photo, told ink from paper, and traced into outlines with vtracer.

use image::{GrayImage, Luma};
use imageproc::geometric_transformations::{Border, Interpolation, warp_into_with};
use kurbo::{BezPath, Point};
use vtracer::ir::PathCmd;
use vtracer::{Clustering, ColorImage, Config, FitMode};

use crate::page::Page;
use crate::template;

/// How finely a box is sampled: about as finely as a 12-megapixel photo of a whole page sees it, so a pen's half
/// millimetre stroke is five pixels wide.
pub const PIXELS_PER_MILLIMETRE: f64 = 10.0;

/// How far in from a box's printed border sampling starts, so the border never touches the ink, even where the photo
/// is a little off.
const INSET: f64 = 0.8;

/// Ink is anything darker than this share of the paper around it, and at least this much darker. The guides, printed in
/// the drop-out colour, stay near the paper's brightness, while a black or blue pen is well below it.
const DARKEST_THRESHOLD: f64 = 0.35;
const LIGHTEST_THRESHOLD: f64 = 0.7;

/// Fewer ink pixels than this, half a square millimetre, is an empty box with some dust in it.
const MINIMUM_INK: usize = 50;

/// vtracer drops specks smaller than this many pixels a side.
const SPECKLE_SIDE: usize = 4;

/// A box's ink, traced: closed outlines in millimetres from the box's top left, y pointing down.
pub struct TracedCell {
    pub outlines: Vec<BezPath>,
}

/// Cuts the box at `index` out of the photo, finds its ink and traces it. An empty box gives no outlines.
pub fn trace(page: &Page, index: usize) -> TracedCell {
    let ink = find_ink(&sample(page, index));
    let Some(ink) = ink else {
        return TracedCell { outlines: Vec::new() };
    };
    TracedCell {
        outlines: trace_ink(&ink),
    }
}

fn sample(page: &Page, index: usize) -> GrayImage {
    let (left, top) = template::cell_origin(index);
    let width = pixels(template::CELL_WIDTH - 2.0 * INSET);
    let height = pixels(template::CELL_HEIGHT - 2.0 * INSET);
    let mut cell = GrayImage::new(width, height);
    let projection = page.projection;
    #[allow(
        clippy::cast_possible_truncation,
        reason = "millimetres on a page fit f32 with room to spare"
    )]
    let (origin_x, origin_y) = ((left + INSET) as f32, (top + INSET) as f32);
    #[allow(clippy::cast_possible_truncation, reason = "a small whole number")]
    let step = (1.0 / PIXELS_PER_MILLIMETRE) as f32;
    warp_into_with(
        &page.brightness,
        |x, y| projection * (origin_x + (x + 0.5) * step, origin_y + (y + 0.5) * step),
        Interpolation::Bilinear,
        Border::Constant(Luma([255])),
        &mut cell,
    );
    cell
}

/// The box's ink as a black and white image for vtracer, or nothing when the box is empty.
fn find_ink(cell: &GrayImage) -> Option<ColorImage> {
    let mut histogram = [0usize; 256];
    for pixel in cell.pixels() {
        histogram[usize::from(pixel[0])] += 1;
    }
    let paper = percentile(&histogram, 0.8);
    let threshold = otsu(&histogram).clamp(scaled(paper, DARKEST_THRESHOLD), scaled(paper, LIGHTEST_THRESHOLD));
    let ink_count: usize = histogram[..usize::from(threshold)].iter().sum();
    if ink_count < MINIMUM_INK {
        return None;
    }
    let (width, height) = cell.dimensions();
    let mut ink = ColorImage::new_w_h(width as usize, height as usize);
    for (x, y, pixel) in cell.enumerate_pixels() {
        let value = if pixel[0] < threshold { 0 } else { 255 };
        ink.set_pixel(x as usize, y as usize, &vtracer::Color::new(value, value, value));
    }
    Some(ink)
}

fn trace_ink(ink: &ColorImage) -> Vec<BezPath> {
    let config = Config {
        clustering: Clustering::Binary,
        mode: FitMode::Spline,
        filter_speckle: SPECKLE_SIDE,
        // Paths are read as numbers, not written to SVG, so they keep their full precision.
        optimize: 0,
        ..Config::default()
    };
    let Ok(pipeline) = config.build() else {
        return Vec::new();
    };
    let Ok(document) = pipeline.run(ink) else {
        return Vec::new();
    };
    document
        .shapes
        .iter()
        .flat_map(|shape| shape.path.subpaths.iter())
        .map(|subpath| to_millimetres(&subpath.commands))
        .collect()
}

fn to_millimetres(commands: &[PathCmd]) -> BezPath {
    let point =
        |p: vtracer::PointF64| Point::new(p.x / PIXELS_PER_MILLIMETRE + INSET, p.y / PIXELS_PER_MILLIMETRE + INSET);
    let mut path = BezPath::new();
    for command in commands {
        match *command {
            PathCmd::MoveTo(to) => path.move_to(point(to)),
            PathCmd::LineTo(to) => path.line_to(point(to)),
            PathCmd::CubicTo(first, second, to) => path.curve_to(point(first), point(second), point(to)),
            PathCmd::Close => path.close_path(),
        }
    }
    path
}

/// The brightness below which `share` of the pixels are.
fn percentile(histogram: &[usize; 256], share: f64) -> u8 {
    let total: usize = histogram.iter().sum();
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a box's pixel count is far below f64's whole numbers, and the share is between 0 and 1"
    )]
    let wanted = (total as f64 * share) as usize;
    let mut seen = 0;
    for (level, count) in histogram.iter().enumerate() {
        seen += count;
        if seen > wanted {
            return u8::try_from(level).unwrap_or(u8::MAX);
        }
    }
    u8::MAX
}

/// Otsu's threshold: the brightness that best splits the box into two groups, ink and paper when there's ink.
fn otsu(histogram: &[usize; 256]) -> u8 {
    #[allow(
        clippy::cast_precision_loss,
        reason = "a box's pixel count is far below f64's whole numbers"
    )]
    let counts: Vec<f64> = histogram.iter().map(|&count| count as f64).collect();
    let total: f64 = counts.iter().sum();
    let weighted_total: f64 = counts
        .iter()
        .enumerate()
        .map(|(level, count)| level_value(level) * count)
        .sum();
    let mut below = 0.0;
    let mut weighted_below = 0.0;
    let mut best = (0.0, 0);
    for (level, count) in counts.iter().enumerate() {
        below += count;
        weighted_below += level_value(level) * count;
        let above = total - below;
        if below == 0.0 || above == 0.0 {
            continue;
        }
        let mean_below = weighted_below / below;
        let mean_above = (weighted_total - weighted_below) / above;
        let between = below * above * (mean_below - mean_above).powi(2);
        if between > best.0 {
            best = (between, level + 1);
        }
    }
    u8::try_from(best.1).unwrap_or(u8::MAX)
}

fn level_value(level: usize) -> f64 {
    #[allow(clippy::cast_precision_loss, reason = "a brightness level is below 256")]
    let value = level as f64;
    value
}

fn scaled(level: u8, share: f64) -> u8 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a share of a level is a level"
    )]
    let scaled = (f64::from(level) * share) as u8;
    scaled
}

fn pixels(millimetres: f64) -> u32 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a box is some 200 pixels a side"
    )]
    let count = (millimetres * PIXELS_PER_MILLIMETRE).round() as u32;
    count
}
