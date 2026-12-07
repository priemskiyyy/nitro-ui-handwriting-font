//! A photo of a filled-in template becomes a font, on the phone.
//!
//! The template is an A4 page with a box for each character and a black square in each corner (`template`). A photo
//! of it is straightened from those squares (`page`), each box is cut out, its ink told from the paper and the light
//! blue guides, and traced into curves with vtracer (`cell`), and the curves become a font through a UFO source that
//! fontc compiles (`font`). Swift and Kotlin drive it box by box, so they can show progress, through the C functions in
//! [`abi`].

mod abi;
mod cell;
mod font;
mod page;
mod template;

pub use abi::*;
