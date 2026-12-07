//! The C functions Swift and the JNI bridge call.
//!
//! A scan lives from the photo to the font made from it. Swift and Kotlin use each one from a single worker thread, so
//! nothing here locks.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::ptr;
use std::slice;

use crate::cell;
use crate::font::{self, FontError, TracedGlyph};
use crate::page::Page;
use crate::template;

/// A photo of the template, its boxes as far as they're traced, and what went wrong last. C sees it only through a
/// pointer.
pub struct HandwritingScan {
    page: Page,
    glyphs: Vec<Option<TracedGlyph>>,
    failure: String,
}

/// Bytes the caller frees with `handwriting_bytes_free`.
#[repr(C)]
pub struct HandwritingBytes {
    /// The bytes, or null when there are none.
    pub data: *mut u8,
    /// How many bytes `data` has.
    pub length: usize,
}

/// Where things are on the template, in millimetres from the top left of an A4 page.
#[repr(C)]
pub struct HandwritingLayout {
    /// The page's width: A4.
    pub page_width: f64,
    /// The page's height: A4.
    pub page_height: f64,
    /// The side of the solid black square in each corner.
    pub marker_size: f64,
    /// How far each marker is from the page's edges.
    pub marker_inset: f64,
    /// The left edge of the first box.
    pub grid_left: f64,
    /// The top edge of the first box.
    pub grid_top: f64,
    /// How many boxes a row has. Boxes follow on row by row.
    pub columns: usize,
    /// A box's width.
    pub cell_width: f64,
    /// A box's height.
    pub cell_height: f64,
    /// The line capitals reach, from a box's top.
    pub cap_line: f64,
    /// The line lowercase letters reach, from a box's top.
    pub x_height_line: f64,
    /// The line every character sits on, from a box's top.
    pub baseline: f64,
}

/// Where things are on the template.
#[unsafe(no_mangle)]
pub extern "C" fn handwriting_template_layout() -> HandwritingLayout {
    HandwritingLayout {
        page_width: template::PAGE_WIDTH,
        page_height: template::PAGE_HEIGHT,
        marker_size: template::MARKER_SIZE,
        marker_inset: template::MARKER_INSET,
        grid_left: template::GRID_LEFT,
        grid_top: template::GRID_TOP,
        columns: template::COLUMNS,
        cell_width: template::CELL_WIDTH,
        cell_height: template::CELL_HEIGHT,
        cap_line: template::CAP_LINE,
        x_height_line: template::X_HEIGHT_LINE,
        baseline: template::BASELINE,
    }
}

/// How many characters the template has a box for.
#[unsafe(no_mangle)]
pub extern "C" fn handwriting_character_count() -> usize {
    template::CHARACTERS.chars().count()
}

/// The character the box at `index`, from 0, is for, as a Unicode scalar value, or 0 past the last box.
#[unsafe(no_mangle)]
pub extern "C" fn handwriting_character(index: usize) -> u32 {
    template::CHARACTERS.chars().nth(index).map_or(0, u32::from)
}

/// The template as a PDF, ready to print: an A4 page with a box for each character.
#[unsafe(no_mangle)]
pub extern "C" fn handwriting_template_pdf() -> HandwritingBytes {
    leak(template::pdf())
}

/// Reads a photo of the filled-in template: `width` by `height` pixels of RGBA, `row_length` bytes from the start of
/// one row to the next. Returns null when the four black squares in the template's corners aren't all in the photo.
/// Destroy the scan with `handwriting_scan_destroy`.
///
/// # Safety
///
/// `rgba` must point to `row_length` times `height` bytes, and `row_length` must be at least `width` times 4.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handwriting_scan_create(
    rgba: *const u8,
    width: u32,
    height: u32,
    row_length: usize,
) -> *mut HandwritingScan {
    if rgba.is_null() || width == 0 || height == 0 || row_length < width as usize * 4 {
        return ptr::null_mut();
    }
    // SAFETY: the caller promises `rgba` points to `row_length` times `height` bytes.
    let pixels = unsafe { slice::from_raw_parts(rgba, row_length * height as usize) };
    let Ok(Ok(page)) = catch_unwind(|| Page::find(pixels, width, height, row_length)) else {
        return ptr::null_mut();
    };
    let glyphs = (0..handwriting_character_count()).map(|_| None).collect();
    Box::into_raw(Box::new(HandwritingScan {
        page,
        glyphs,
        failure: String::new(),
    }))
}

/// Destroys a scan.
///
/// # Safety
///
/// `scan` must come from `handwriting_scan_create`, and not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handwriting_scan_destroy(scan: *mut HandwritingScan) {
    // SAFETY: the caller promises the scan came from `handwriting_scan_create` and gives up its pointer.
    drop(unsafe { Box::from_raw(scan) });
}

/// Cuts the box at `index`, from 0, out of the photo, tells its ink from the paper and the guides, and traces the ink
/// with vtracer. Returns whether the box had ink in it. Tracing a box again replaces what it gave before.
///
/// # Safety
///
/// `scan` must come from `handwriting_scan_create`, and nothing else may use it during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handwriting_scan_trace(scan: *mut HandwritingScan, index: usize) -> bool {
    // SAFETY: the caller promises a live scan that only this call uses.
    let scan = unsafe { &mut *scan };
    let Some(character) = template::CHARACTERS.chars().nth(index) else {
        return false;
    };
    let traced = catch_unwind(AssertUnwindSafe(|| cell::trace(&scan.page, index)));
    let outlines = traced.map(|traced| traced.outlines).unwrap_or_default();
    let has_ink = !outlines.is_empty();
    scan.glyphs[index] = has_ink.then_some(TracedGlyph { character, outlines });
    has_ink
}

/// How many of the boxes traced so far had writing in them: the characters a font built now would have a glyph for.
///
/// # Safety
///
/// `scan` must come from `handwriting_scan_create`, and nothing may change it during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handwriting_scan_glyph_count(scan: *const HandwritingScan) -> usize {
    // SAFETY: the caller promises a live scan that nothing changes during the call.
    let scan = unsafe { &*scan };
    scan.glyphs.iter().flatten().count()
}

/// Builds a font from the boxes traced so far, named with the `family_length` bytes of UTF-8 at `family`, and returns
/// it as the bytes of a TrueType file. Its source is written, as a UFO, into the folder whose path is the
/// `directory_length` bytes of UTF-8 at `directory`. When the font can't be built, the bytes are null and
/// `handwriting_scan_failure` says why.
///
/// # Safety
///
/// `scan` must come from `handwriting_scan_create`, and nothing else may use it during the call. `family` and
/// `directory` must point to as many bytes as their lengths say, unless those are 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handwriting_scan_font(
    scan: *mut HandwritingScan,
    family: *const u8,
    family_length: usize,
    directory: *const u8,
    directory_length: usize,
) -> HandwritingBytes {
    // SAFETY: the caller promises a live scan that only this call uses.
    let scan = unsafe { &mut *scan };
    // SAFETY: the caller promises `family` points to `family_length` bytes.
    let family = String::from_utf8_lossy(unsafe { slice_or_empty(family, family_length) })
        .trim()
        .to_owned();
    // SAFETY: the caller promises `directory` points to `directory_length` bytes.
    let directory = String::from_utf8_lossy(unsafe { slice_or_empty(directory, directory_length) }).into_owned();
    let family = if family.is_empty() {
        "My Handwriting".to_owned()
    } else {
        family
    };
    let glyphs: Vec<&TracedGlyph> = scan.glyphs.iter().flatten().collect();
    let built = catch_unwind(AssertUnwindSafe(|| {
        font::build(&glyphs, &family, Path::new(&directory))
    }));
    let failure = match built {
        Ok(Ok(bytes)) => return leak(bytes),
        Ok(Err(FontError::NoGlyphs)) => "None of the boxes has writing in it.".to_owned(),
        Ok(Err(FontError::Source(message))) => format!("The font's source couldn't be written: {message}"),
        Ok(Err(FontError::Compile(message))) => format!("fontc couldn't compile the font: {message}"),
        Err(_) => "fontc stopped with an internal error.".to_owned(),
    };
    scan.failure = failure;
    HandwritingBytes {
        data: ptr::null_mut(),
        length: 0,
    }
}

/// Why the last `handwriting_scan_font` built no font, as UTF-8 without a terminating NUL, `length` bytes long. It
/// belongs to the scan, and lasts until the next call that changes the scan.
///
/// # Safety
///
/// `scan` must come from `handwriting_scan_create`, and nothing may change it during the call. `length` must point to
/// a `usize` this call can write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handwriting_scan_failure(scan: *const HandwritingScan, length: *mut usize) -> *const u8 {
    // SAFETY: the caller promises a live scan that nothing changes during the call.
    let scan = unsafe { &*scan };
    // SAFETY: the caller promises `length` can be written.
    unsafe { length.write(scan.failure.len()) };
    scan.failure.as_ptr()
}

/// Frees bytes from `handwriting_template_pdf` or `handwriting_scan_font`. Null bytes are left alone.
///
/// # Safety
///
/// `bytes` must come from one of those functions, as it returned them, and not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handwriting_bytes_free(bytes: HandwritingBytes) {
    if bytes.data.is_null() {
        return;
    }
    // SAFETY: the caller promises the bytes came from `leak`, which made them from a boxed slice of this length.
    drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(bytes.data, bytes.length)) });
}

fn leak(bytes: Vec<u8>) -> HandwritingBytes {
    let length = bytes.len();
    let data = Box::into_raw(bytes.into_boxed_slice()).cast::<u8>();
    HandwritingBytes { data, length }
}

/// # Safety
///
/// `data` must point to `length` bytes, unless `length` is 0.
unsafe fn slice_or_empty<'a>(data: *const u8, length: usize) -> &'a [u8] {
    if length == 0 || data.is_null() {
        return &[];
    }
    // SAFETY: the caller promises `data` points to `length` bytes.
    unsafe { slice::from_raw_parts(data, length) }
}
