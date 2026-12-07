//! Finding the template's four corner markers in a photo, and the projection from the page to the photo that they give.

use image::{GrayImage, ImageBuffer, Luma, imageops};
use imageproc::contrast::otsu_level;
use imageproc::geometric_transformations::Projection;
use imageproc::geometry::convex_hull;
use imageproc::point::Point;
use imageproc::region_labelling::{Connectivity, connected_components};

use crate::template;

/// The longest side the photo is shrunk to before markers are looked for: enough for a marker to be some 40 pixels
/// across when the page fills the photo, and few enough pixels for that search to take a few milliseconds.
const SEARCH_SIDE: u32 = 1200;

/// How much of a marker's convex hull it fills: a square seen at an angle is still a solid convex quadrilateral, while
/// letters, words and shadows leave much of their hull empty.
const MARKER_SOLIDITY: f64 = 0.85;

/// A photo's brightness, and where the template's page is in it.
pub struct Page {
    /// Each pixel's brightest channel. Ink is dark in every channel, while paper and the guides printed in the drop-out
    /// colour are bright in at least one, so this is where the guides vanish.
    pub brightness: GrayImage,
    /// From millimetres on the page to pixels in the photo.
    pub projection: Projection,
}

/// Why a photo couldn't be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageError {
    /// The four black squares in the template's corners weren't all found.
    MarkersNotFound,
}

impl Page {
    /// Finds the template in a photo of `width` by `height` RGBA pixels, `row_length` bytes from one row to the next.
    pub fn find(rgba: &[u8], width: u32, height: u32, row_length: usize) -> Result<Self, PageError> {
        let brightness = brightest_channel(rgba, width, height, row_length);
        let markers = find_markers(&brightness).ok_or(PageError::MarkersNotFound)?;
        let projection = Projection::from_control_points(to_f32(template::marker_centres()), markers)
            .ok_or(PageError::MarkersNotFound)?;
        Ok(Self { brightness, projection })
    }
}

fn brightest_channel(rgba: &[u8], width: u32, height: u32, row_length: usize) -> GrayImage {
    let row_pixels = width as usize * 4;
    let pixels = rgba
        .chunks(row_length)
        .take(height as usize)
        .flat_map(|row| row[..row_pixels].as_chunks::<4>().0)
        .map(|[red, green, blue, _]| *red.max(green).max(blue))
        .collect();
    GrayImage::from_raw(width, height, pixels).unwrap_or_else(|| GrayImage::new(width, height))
}

/// The centres of the four markers in the photo, in pixels, clockwise from the top left.
fn find_markers(brightness: &GrayImage) -> Option<[(f32, f32); 4]> {
    let (width, height) = brightness.dimensions();
    let shrink = width.max(height).div_ceil(SEARCH_SIDE).max(1);
    let small = imageops::thumbnail(brightness, width / shrink, height / shrink);
    let level = otsu_level(&small);
    let dark = GrayImage::from_fn(small.width(), small.height(), |x, y| {
        Luma([if small.get_pixel(x, y)[0] < level { 255 } else { 0 }])
    });
    let labels = connected_components(&dark, Connectivity::Eight, Luma([0]));
    let candidates = marker_candidates(&labels);
    let corners = pick_corners(&candidates)?;
    #[allow(clippy::cast_precision_loss, reason = "the shrink factor is a small whole number")]
    let scale = shrink as f32;
    Some(corners.map(|(x, y)| ((x + 0.5) * scale, (y + 0.5) * scale)))
}

/// What's known of one dark blob in the shrunk photo, from one pass over the labels.
#[derive(Clone, Copy)]
struct Blob {
    label: u32,
    area: u64,
    sum_x: u64,
    sum_y: u64,
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

/// The centres of dark blobs that look like markers: solid, square enough, not too small or big for a page that fills
/// between a third and all of the photo, and clear of the photo's edges, where a dark table or a shadow would touch.
fn marker_candidates(labels: &ImageBuffer<Luma<u32>, Vec<u32>>) -> Vec<(f32, f32)> {
    let (width, height) = labels.dimensions();
    let short_side = f64::from(width.min(height));
    let smallest_side = short_side * 0.33 * template::MARKER_SIZE / template::PAGE_WIDTH;
    let largest_side = short_side * 1.3 * template::MARKER_SIZE / template::PAGE_WIDTH;
    collect_blobs(labels)
        .into_iter()
        .filter(|blob| blob.left > 0 && blob.top > 0 && blob.right < width - 1 && blob.bottom < height - 1)
        .filter(|blob| {
            #[allow(
                clippy::cast_precision_loss,
                reason = "a blob's area is far below f64's whole numbers"
            )]
            let side = (blob.area as f64).sqrt();
            side >= smallest_side && side <= largest_side
        })
        .filter(|blob| {
            let aspect = f64::from(blob.right - blob.left + 1) / f64::from(blob.bottom - blob.top + 1);
            (0.5..=2.0).contains(&aspect)
        })
        // Last, since it's the one check that needs a blob's pixels, which only the few blobs left have to gather.
        .filter(|blob| solidity(blob, pixels_of(labels, blob)) >= MARKER_SOLIDITY)
        .map(|blob| {
            #[allow(
                clippy::cast_precision_loss,
                clippy::cast_possible_truncation,
                reason = "sums of pixel coordinates in a shrunk photo fit f64, and its coordinates fit f32"
            )]
            let centre = (
                (blob.sum_x as f64 / blob.area as f64) as f32,
                (blob.sum_y as f64 / blob.area as f64) as f32,
            );
            centre
        })
        .collect()
}

fn collect_blobs(labels: &ImageBuffer<Luma<u32>, Vec<u32>>) -> Vec<Blob> {
    let mut blobs: Vec<Option<Blob>> = Vec::new();
    for (x, y, label) in labels.enumerate_pixels() {
        let label = label[0];
        if label == 0 {
            continue;
        }
        let index = label as usize;
        if blobs.len() <= index {
            blobs.resize(index + 1, None);
        }
        let blob = blobs[index].get_or_insert(Blob {
            label,
            area: 0,
            sum_x: 0,
            sum_y: 0,
            left: x,
            top: y,
            right: x,
            bottom: y,
        });
        blob.area += 1;
        blob.sum_x += u64::from(x);
        blob.sum_y += u64::from(y);
        blob.left = blob.left.min(x);
        blob.top = blob.top.min(y);
        blob.right = blob.right.max(x);
        blob.bottom = blob.bottom.max(y);
    }
    blobs.into_iter().flatten().collect()
}

/// The blob's pixels, found in its bounding box.
fn pixels_of(labels: &ImageBuffer<Luma<u32>, Vec<u32>>, blob: &Blob) -> Vec<Point<i32>> {
    (blob.top..=blob.bottom)
        .flat_map(|y| (blob.left..=blob.right).map(move |x| (x, y)))
        .filter(|&(x, y)| labels.get_pixel(x, y)[0] == blob.label)
        .map(|(x, y)| {
            #[allow(
                clippy::cast_possible_wrap,
                reason = "a shrunk photo is at most SEARCH_SIDE pixels on a side"
            )]
            let point = Point::new(x as i32, y as i32);
            point
        })
        .collect()
}

/// How much of its convex hull a blob fills. The hull runs through pixel centres, so a blob's area is counted the same
/// way, without the half pixel all round its edge.
fn solidity(blob: &Blob, pixels: Vec<Point<i32>>) -> f64 {
    let hull_area = polygon_area(&convex_hull(pixels));
    if hull_area <= 0.0 {
        return 0.0;
    }
    let edge = f64::from(blob.right - blob.left + blob.bottom - blob.top);
    #[allow(
        clippy::cast_precision_loss,
        reason = "a blob's area is far below f64's whole numbers"
    )]
    let inner_area = blob.area as f64 - edge;
    inner_area / hull_area
}

fn polygon_area(points: &[Point<i32>]) -> f64 {
    let twice: i64 = points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| i64::from(a.x) * i64::from(b.y) - i64::from(b.x) * i64::from(a.y))
        .sum();
    #[allow(clippy::cast_precision_loss, reason = "twice a shrunk photo's area fits f64 exactly")]
    let area = twice.abs() as f64 / 2.0;
    area
}

/// The candidates nearest the photo's four corners, clockwise from the top left, if they're four different ones.
fn pick_corners(candidates: &[(f32, f32)]) -> Option<[(f32, f32); 4]> {
    let top_left = extreme(candidates, |(x, y)| -x - y)?;
    let top_right = extreme(candidates, |(x, y)| x - y)?;
    let bottom_right = extreme(candidates, |(x, y)| x + y)?;
    let bottom_left = extreme(candidates, |(x, y)| y - x)?;
    let corners = [top_left, top_right, bottom_right, bottom_left];
    let is_distinct = corners
        .iter()
        .enumerate()
        .all(|(index, corner)| !corners[..index].contains(corner));
    if !is_distinct {
        return None;
    }
    Some(corners)
}

fn extreme(candidates: &[(f32, f32)], score: impl Fn((f32, f32)) -> f32) -> Option<(f32, f32)> {
    candidates
        .iter()
        .copied()
        .max_by(|a, b| score(*a).total_cmp(&score(*b)))
}

fn to_f32(points: [(f64, f64); 4]) -> [(f32, f32); 4] {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "millimetres on a page fit f32 with room to spare"
    )]
    points.map(|(x, y)| (x as f32, y as f32))
}
