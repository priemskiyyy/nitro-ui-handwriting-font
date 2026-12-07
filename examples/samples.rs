//! Photos of the template filled in by different hands, for showing what the app makes of each. Every font in
//! `samples/fonts/` is written into the template, photographed on a different table, then scanned into a font, the way
//! the app does, to check it gives all 75 characters. Writes `samples/<font>.jpg`, the photo to put in a phone's
//! library, and `samples/previews.png`, a line set in each font the scanner made.
//!
//!   cargo run --release --example samples
//!
//! The fonts are typefaces, not anyone's handwriting: free ones from Google Fonts, under the OFL or Apache licence.

#[path = "../tests/support/mod.rs"]
mod support;

use std::fs;
use std::path::Path;

use handwriting_core::{
    handwriting_bytes_free, handwriting_character_count, handwriting_scan_create, handwriting_scan_destroy,
    handwriting_scan_font, handwriting_scan_trace,
};
use image::RgbaImage;
use image::codecs::jpeg::JpegEncoder;
use support::{Scene, WOODEN_TABLE};
use tiny_skia::{Color, Pixmap};

/// A different table, pen and light for each photo, so they look taken at different desks.
const SCENES: [Scene; 6] = [
    WOODEN_TABLE,
    // A grey desk by a window in daylight, turned the other way, with a black pen.
    Scene {
        corners: [(250.0, 380.0), (2760.0, 470.0), (2830.0, 3720.0), (160.0, 3630.0)],
        table: [118, 122, 128],
        ink: [20, 20, 22],
        shade: 0.22,
        tint: [0.93, 0.97, 1.0],
    },
    // A white desk, the page held nearer the camera, with a blue ballpoint.
    Scene {
        corners: [(170.0, 300.0), (2880.0, 260.0), (2930.0, 3850.0), (110.0, 3880.0)],
        table: [222, 219, 212],
        ink: [32, 52, 128],
        shade: 0.25,
        tint: [1.0, 0.98, 0.95],
    },
    // A dark walnut table under a warm lamp.
    Scene {
        corners: [(390.0, 470.0), (2650.0, 520.0), (2800.0, 3700.0), (250.0, 3790.0)],
        table: [48, 38, 33],
        ink: [24, 22, 26],
        shade: 0.35,
        tint: [1.0, 0.9, 0.76],
    },
    // A green cutting mat in office light.
    Scene {
        corners: [(300.0, 360.0), (2740.0, 400.0), (2880.0, 3800.0), (180.0, 3740.0)],
        table: [58, 98, 80],
        ink: [18, 20, 30],
        shade: 0.2,
        tint: [0.96, 1.0, 0.97],
    },
    // A light oak table in the afternoon, turned a little more.
    Scene {
        corners: [(420.0, 330.0), (2760.0, 430.0), (2760.0, 3800.0), (260.0, 3640.0)],
        table: [178, 142, 100],
        ink: [26, 30, 60],
        shade: 0.3,
        tint: [1.0, 0.95, 0.86],
    },
];

const ROW_HEIGHT: u32 = 110;

fn main() {
    let output = Path::new("samples");
    let mut fonts: Vec<_> = fs::read_dir(output.join("fonts"))
        .expect("a samples/fonts folder with fonts in it")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "ttf"))
        .collect();
    fonts.sort();
    let mut previews =
        Pixmap::new(2400, ROW_HEIGHT * u32::try_from(fonts.len()).expect("a few fonts")).expect("a pixmap");
    previews.fill(Color::WHITE);
    for (index, path) in fonts.iter().enumerate() {
        let name = path.file_stem().and_then(|stem| stem.to_str()).expect("a UTF-8 name");
        let photo = support::photo_in(&fs::read(path).expect("the font read"), &SCENES[index % SCENES.len()]);
        let (traced, font) = scanned(&photo, name);
        println!("{name}: {traced} of {} boxes traced", handwriting_character_count());
        #[allow(clippy::cast_precision_loss, reason = "a row's position is a few thousand pixels")]
        let baseline = (u32::try_from(index).expect("a few fonts") * ROW_HEIGHT) as f32 + 75.0;
        support::set_line(&mut previews, &font, support::PANGRAM, baseline);
        let image = RgbaImage::from_raw(photo.width, photo.height, photo.rgba).expect("an image");
        let file = fs::File::create(output.join(format!("{name}.jpg"))).expect("a photo file");
        JpegEncoder::new_with_quality(file, 90)
            .encode_image(&image::DynamicImage::ImageRgba8(image).to_rgb8())
            .expect("the photo saved");
    }
    previews
        .save_png(output.join("previews.png"))
        .expect("the previews saved");
}

/// Scans the photo as the app does: how many boxes had writing in them, and the font made from them.
fn scanned(photo: &support::Photo, family: &str) -> (usize, Vec<u8>) {
    // SAFETY: the photo's pixels are its width times height times 4 bytes, with no padding between rows.
    let scan =
        unsafe { handwriting_scan_create(photo.rgba.as_ptr(), photo.width, photo.height, photo.width as usize * 4) };
    assert!(!scan.is_null(), "{family}: the markers were found");
    let traced = (0..handwriting_character_count())
        // SAFETY: the scan is live and only this thread uses it.
        .filter(|index| unsafe { handwriting_scan_trace(scan, *index) })
        .count();
    let directory = "target/samples";
    fs::create_dir_all(directory).expect("a folder for the font's source");
    // SAFETY: the scan is live and only this thread uses it, and the strings are as long as their lengths say.
    let font =
        unsafe { handwriting_scan_font(scan, family.as_ptr(), family.len(), directory.as_ptr(), directory.len()) };
    assert!(!font.data.is_null(), "{family}: a font was built");
    // SAFETY: the font's bytes are live until they're freed below.
    let bytes = unsafe { std::slice::from_raw_parts(font.data, font.length) }.to_vec();
    // SAFETY: the bytes came from handwriting_scan_font and aren't used again.
    unsafe { handwriting_bytes_free(font) };
    // SAFETY: the scan came from handwriting_scan_create and isn't used again.
    unsafe { handwriting_scan_destroy(scan) };
    (traced, bytes)
}
