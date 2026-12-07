//! Runs the whole pipeline on a made-up photo and says how long each step took. Writes the photo, the font and a line
//! set in it to `target/spike/`, to look at.
//!
//!   cargo run --release --example spike

#[path = "../tests/support/mod.rs"]
mod support;

use std::fs;
use std::path::Path;
use std::time::Instant;

use handwriting_core::{
    handwriting_bytes_free, handwriting_character_count, handwriting_scan_create, handwriting_scan_destroy,
    handwriting_scan_font, handwriting_scan_trace,
};
use tiny_skia::{Color, Pixmap};

fn main() {
    let output = Path::new("target/spike");
    fs::create_dir_all(output).expect("an output folder");
    let started = Instant::now();
    let photo = support::filled_photo();
    println!("made the photo in {:?}", started.elapsed());
    image::save_buffer(
        output.join("photo.png"),
        &photo.rgba,
        photo.width,
        photo.height,
        image::ColorType::Rgba8,
    )
    .expect("the photo saved");

    let started = Instant::now();
    // SAFETY: the photo's pixels are its width times height times 4 bytes, with no padding between rows.
    let scan =
        unsafe { handwriting_scan_create(photo.rgba.as_ptr(), photo.width, photo.height, photo.width as usize * 4) };
    assert!(!scan.is_null(), "the markers were found");
    println!("found the page in {:?}", started.elapsed());

    let started = Instant::now();
    let mut traced = 0;
    for index in 0..handwriting_character_count() {
        // SAFETY: the scan is live and only this thread uses it.
        if unsafe { handwriting_scan_trace(scan, index) } {
            traced += 1;
        }
    }
    let tracing = started.elapsed();
    println!(
        "traced {traced} boxes in {tracing:?}, {:?} a box",
        tracing / u32::try_from(traced).unwrap_or(1)
    );

    let started = Instant::now();
    let family = "Spike Hand";
    let directory = output.to_str().expect("a UTF-8 path");
    // SAFETY: the scan is live and only this thread uses it, and the strings are as long as their lengths say.
    let font =
        unsafe { handwriting_scan_font(scan, family.as_ptr(), family.len(), directory.as_ptr(), directory.len()) };
    assert!(!font.data.is_null(), "a font was built");
    println!("built the font in {:?}: {} bytes", started.elapsed(), font.length);
    // SAFETY: the font's bytes are live until they're freed below.
    let bytes = unsafe { std::slice::from_raw_parts(font.data, font.length) }.to_vec();
    // SAFETY: the bytes came from handwriting_scan_font and aren't used again.
    unsafe { handwriting_bytes_free(font) };
    // SAFETY: the scan came from handwriting_scan_create and isn't used again.
    unsafe { handwriting_scan_destroy(scan) };
    fs::write(output.join("SpikeHand.ttf"), &bytes).expect("the font saved");
    let mut line = Pixmap::new(2400, 120).expect("a pixmap");
    line.fill(Color::WHITE);
    support::set_line(&mut line, &bytes, support::PANGRAM, 80.0);
    line.save_png(output.join("line.png")).expect("the line saved");
}
