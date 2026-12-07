//! The C ABI's contract, tested only through the functions Swift and the JNI bridge call, on photos of the template
//! filled in with Patrick Hand.

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::{fs, slice};

use handwriting_core::{
    HandwritingScan, handwriting_bytes_free, handwriting_scan_create, handwriting_scan_destroy,
    handwriting_scan_failure, handwriting_scan_font, handwriting_scan_glyph_count, handwriting_scan_trace,
    handwriting_template_pdf,
};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::prelude::{FontRef, LocationRef, Size};
use skrifa::raw::TableProvider;
use skrifa::string::StringId;
use skrifa::{GlyphId, MetadataProvider};
use support::Photo;

const FAMILY: &str = "Contract Hand";
const CYRILLIC_FAMILY: &str = "Почерк Жени";

/// A scan that destroys itself, so a failing assertion doesn't leak it.
struct Scan(*mut HandwritingScan);

impl Scan {
    fn of(photo: &Photo) -> Option<Self> {
        // SAFETY: the photo's pixels are its width times height times 4 bytes, with no padding between rows.
        let scan = unsafe {
            handwriting_scan_create(photo.rgba.as_ptr(), photo.width, photo.height, photo.width as usize * 4)
        };
        // Made only for a live scan: dropping one around null would destroy null.
        (!scan.is_null()).then(|| Self(scan))
    }

    /// Traces every box, and returns how many had writing in them.
    fn trace_all(&self) -> usize {
        // SAFETY: the scan is live and only this thread uses it.
        (0..support::characters().len())
            .filter(|&index| unsafe { handwriting_scan_trace(self.0, index) })
            .count()
    }

    fn glyph_count(&self) -> usize {
        // SAFETY: the scan is live and only this thread uses it.
        unsafe { handwriting_scan_glyph_count(self.0) }
    }

    /// The font built from the boxes traced, or why there's none.
    fn font(&self, family: &str) -> Result<Vec<u8>, String> {
        let directory = scratch_folder(family);
        let directory = directory.to_str().expect("a UTF-8 path");
        // SAFETY: the scan is live and only this thread uses it, and the strings are as long as their lengths say.
        let bytes = unsafe {
            handwriting_scan_font(
                self.0,
                family.as_ptr(),
                family.len(),
                directory.as_ptr(),
                directory.len(),
            )
        };
        if bytes.data.is_null() {
            let mut length = 0;
            // SAFETY: the scan is live, and `length` can be written.
            let message = unsafe { handwriting_scan_failure(self.0, &raw mut length) };
            // SAFETY: the failure is `length` bytes long, and lasts until the scan changes.
            return Err(String::from_utf8_lossy(unsafe { slice::from_raw_parts(message, length) }).into_owned());
        }
        // SAFETY: the font's bytes are live until they're freed below.
        let font = unsafe { slice::from_raw_parts(bytes.data, bytes.length) }.to_vec();
        // SAFETY: the bytes came from handwriting_scan_font and aren't used again.
        unsafe { handwriting_bytes_free(bytes) };
        Ok(font)
    }
}

impl Drop for Scan {
    fn drop(&mut self) {
        // SAFETY: the scan came from handwriting_scan_create and isn't used again.
        unsafe { handwriting_scan_destroy(self.0) };
    }
}

/// The fonts built from one photo of the whole template filled in, under a Latin name and a Cyrillic one.
struct FilledFonts {
    latin: Vec<u8>,
    cyrillic: Vec<u8>,
    traced_count: usize,
}

fn filled_fonts() -> &'static FilledFonts {
    static FONTS: OnceLock<FilledFonts> = OnceLock::new();
    FONTS.get_or_init(|| {
        let scan = Scan::of(support::filled_photo()).expect("the markers were found");
        let traced_count = scan.trace_all();
        FilledFonts {
            latin: scan.font(FAMILY).expect("a font"),
            cyrillic: scan.font(CYRILLIC_FAMILY).expect("a font"),
            traced_count,
        }
    })
}

fn scratch_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("contract").join(name);
    fs::create_dir_all(&folder).expect("a scratch folder");
    folder
}

fn glyph(font: &FontRef, character: char) -> GlyphId {
    font.charmap()
        .map(character)
        .unwrap_or_else(|| panic!("the font has a glyph for {character:?}"))
}

fn lowest_point(font: &FontRef, character: char) -> f32 {
    let bounds = font
        .glyph_metrics(Size::unscaled(), LocationRef::default())
        .bounds(glyph(font, character));
    bounds.unwrap_or_else(|| panic!("{character:?} has an outline")).y_min
}

/// Each contour's signed area in font units, y up: positive runs counterclockwise, negative clockwise.
fn contour_areas(font: &FontRef, character: char) -> Vec<f32> {
    let outline = font.outline_glyphs().get(glyph(font, character)).expect("an outline");
    let mut pen = AreaPen::default();
    outline
        .draw(
            DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
            &mut pen,
        )
        .expect("drawn");
    pen.areas
}

/// Adds up the shoelace area of each contour's points, control points included, which is close enough for its sign.
#[derive(Default)]
struct AreaPen {
    areas: Vec<f32>,
    start: (f32, f32),
    last: (f32, f32),
    area: f32,
}

impl AreaPen {
    fn to(&mut self, x: f32, y: f32) {
        self.area += (self.last.0 * y - x * self.last.1) / 2.0;
        self.last = (x, y);
    }
}

impl OutlinePen for AreaPen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.start = (x, y);
        self.last = (x, y);
        self.area = 0.0;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.to(x, y);
    }
    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.to(cx0, cy0);
        self.to(x, y);
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.to(cx0, cy0);
        self.to(cx1, cy1);
        self.to(x, y);
    }
    fn close(&mut self) {
        let (x, y) = self.start;
        self.to(x, y);
        self.areas.push(self.area);
    }
}

#[test]
fn every_character_on_the_template_has_a_glyph_in_the_font() {
    let fonts = filled_fonts();
    let font = FontRef::new(&fonts.latin).expect("the font parses");
    assert_eq!(
        fonts.traced_count,
        support::characters().len(),
        "every box had writing in it"
    );
    for character in support::characters() {
        glyph(&font, character);
    }
    for curly in ['\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', ' ', '\u{00A0}'] {
        glyph(&font, curly);
    }
}

#[test]
fn letters_with_descenders_reach_below_the_baseline_and_round_letters_sit_on_it() {
    let font = FontRef::new(&filled_fonts().latin).expect("the font parses");
    for character in ['g', 'j', 'p', 'q', 'y'] {
        let lowest = lowest_point(&font, character);
        assert!(lowest < -120.0, "{character:?} reaches below the baseline, to {lowest}");
    }
    for character in ['a', 'c', 'e', 'm', 'n', 'o', 's', 'u', 'x', 'z', 'H', 'O', '0'] {
        let lowest = lowest_point(&font, character);
        assert!(
            (-60.0..60.0).contains(&lowest),
            "{character:?} sits on the baseline, its lowest point at {lowest}"
        );
    }
}

#[test]
fn outer_contours_run_clockwise_and_holes_counterclockwise_as_truetype_wants() {
    let font = FontRef::new(&filled_fonts().latin).expect("the font parses");
    for character in support::characters() {
        let total: f32 = contour_areas(&font, character).iter().sum();
        assert!(
            total < 0.0,
            "{character:?} has ink, so its contours add up clockwise, not to {total}"
        );
    }
    for character in ['o', 'O', '0', 'A', 'B', 'a', 'e', 'p', '@'] {
        let areas = contour_areas(&font, character);
        let outer = areas
            .iter()
            .copied()
            .reduce(|largest, area| if area.abs() > largest.abs() { area } else { largest });
        assert!(
            outer.is_some_and(|area| area < 0.0),
            "{character:?}'s outline runs clockwise: {areas:?}"
        );
        assert!(
            areas.iter().any(|&area| area > 0.0),
            "{character:?} has a hole running counterclockwise: {areas:?}"
        );
    }
}

#[test]
fn the_font_passes_the_opentype_sanitizer_without_warnings() {
    let path = scratch_folder("sanitizer").join("Contract Hand.ttf");
    fs::write(&path, &filled_fonts().latin).expect("the font written");
    // opentype-sanitizer comes from pip: python3 -m venv .venv && .venv/bin/pip install opentype-sanitizer
    let python = std::env::var("OTS_PYTHON")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/.venv/bin/python").to_owned());
    let output = Command::new(&python)
        .args(["-m", "ots"])
        .arg(&path)
        .output()
        .unwrap_or_else(|error| panic!("{python} runs opentype-sanitizer: {error}"));
    let report = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "OTS accepts the font: {report}");
    // OTS fixes some faults and still says it sanitized the font, so its warnings fail the test too.
    assert!(!report.contains("WARNING"), "OTS has no warnings: {report}");
}

#[test]
fn the_font_may_be_installed_and_embedded_anywhere() {
    let font = FontRef::new(&filled_fonts().latin).expect("the font parses");
    let fs_type = font.os2().expect("an OS/2 table").fs_type();
    assert_eq!(
        fs_type, 0,
        "the handwriting is the writer's own, so nothing restricts embedding it"
    );
}

#[test]
fn the_family_name_is_kept_in_any_script_and_postscript_gets_an_ascii_name() {
    let font = FontRef::new(&filled_fonts().cyrillic).expect("the font parses");
    let name = |id| {
        font.localized_strings(id)
            .english_or_first()
            .map(|name| name.to_string())
    };
    assert_eq!(name(StringId::FAMILY_NAME).as_deref(), Some(CYRILLIC_FAMILY));
    assert_eq!(name(StringId::POSTSCRIPT_NAME).as_deref(), Some("Handwriting-Regular"));
    let latin = FontRef::new(&filled_fonts().latin).expect("the font parses");
    let latin_name = latin
        .localized_strings(StringId::POSTSCRIPT_NAME)
        .english_or_first()
        .map(|name| name.to_string());
    assert_eq!(latin_name.as_deref(), Some("ContractHand-Regular"));
}

#[test]
fn an_empty_box_gives_no_glyph_and_the_rest_still_make_a_font() {
    let photo = support::partly_filled_photo(|character| character.is_ascii_uppercase());
    let scan = Scan::of(&photo).expect("the markers were found");
    assert_eq!(scan.trace_all(), 26, "only the capitals had writing in them");
    assert_eq!(scan.glyph_count(), 26);
    let bytes = scan.font("Capitals").expect("a font");
    let font = FontRef::new(&bytes).expect("the font parses");
    assert!(font.charmap().map('A').is_some(), "A has a glyph");
    assert!(font.charmap().map('a').is_none(), "a's box was empty, so it has none");
}

#[test]
fn a_template_with_every_box_empty_makes_no_font_and_says_why() {
    let scan = Scan::of(&support::partly_filled_photo(|_| false)).expect("the markers were found");
    assert_eq!(scan.trace_all(), 0, "the guides alone aren't writing");
    assert_eq!(
        scan.font("Nothing"),
        Err("None of the boxes has writing in it.".to_owned())
    );
}

#[test]
fn a_photo_without_the_corner_markers_is_turned_away() {
    let table = Photo {
        rgba: [92, 74, 58, 255].repeat(800 * 600),
        width: 800,
        height: 600,
    };
    assert!(Scan::of(&table).is_none(), "there's no template in a photo of a table");
}

#[test]
fn the_template_is_a_one_page_pdf() {
    let bytes = handwriting_template_pdf();
    // SAFETY: the bytes are live until they're freed below.
    let pdf = unsafe { slice::from_raw_parts(bytes.data, bytes.length) }.to_vec();
    // SAFETY: the bytes came from handwriting_template_pdf and aren't used again.
    unsafe { handwriting_bytes_free(bytes) };
    assert!(pdf.starts_with(b"%PDF-"), "it's a PDF");
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("/Count 1"), "it has one page");
}
