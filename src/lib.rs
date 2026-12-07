//! A photo of a filled-in template becomes a font, on the phone.
//!
//! The template is an A4 page with a box for each character and a black square in each corner (`template`). A photo
//! of it is straightened from those squares (`page`), and each box is cut out of it, with its ink told from the paper
//! and the guides (`cell`).

mod cell;
mod page;
mod template;
