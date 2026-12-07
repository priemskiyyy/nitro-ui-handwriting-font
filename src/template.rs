//! The printed template: where its corner markers, boxes and guide lines are on an A4 page, in millimetres from the
//! page's top left, and the PDF that prints it.

use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str};

/// The characters the template has a box for, in the order of the boxes: row by row, from the top left.
pub const CHARACTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.,!?'\"-()&@:;";

/// An A4 page.
pub const PAGE_WIDTH: f64 = 210.0;
pub const PAGE_HEIGHT: f64 = 297.0;

/// The solid black squares in the page's corners, which the photo is straightened from.
pub const MARKER_SIZE: f64 = 10.0;
/// How far each marker is from the page's edges.
pub const MARKER_INSET: f64 = 10.0;

/// Eight boxes a row, in ten rows, has room for every character with five boxes to spare.
pub const COLUMNS: usize = 8;
pub const GRID_LEFT: f64 = 15.0;
pub const GRID_TOP: f64 = 30.0;
pub const CELL_WIDTH: f64 = 22.5;
pub const CELL_HEIGHT: f64 = 24.5;

/// The guide lines in a box, from its top: capitals reach the cap line, lowercase letters the x-height line, and every
/// letter sits on the baseline, with room below it for g, j, p, q and y.
pub const CAP_LINE: f64 = 6.0;
pub const X_HEIGHT_LINE: f64 = 10.5;
pub const BASELINE: f64 = 18.0;

/// The light blue that the guides are printed in. Each channel is as bright as paper in at least one of them, so the
/// guides drop out when ink is told from paper by its brightest channel, and only what was written stays.
pub const DROP_OUT_RGB: (f32, f32, f32) = (0.62, 0.80, 1.0);

/// Millimetres to PDF points.
const POINTS_PER_MILLIMETRE: f32 = 72.0 / 25.4;

/// The centres of the four markers, clockwise from the top left.
pub fn marker_centres() -> [(f64, f64); 4] {
    let near = MARKER_INSET + MARKER_SIZE / 2.0;
    let right = PAGE_WIDTH - near;
    let bottom = PAGE_HEIGHT - near;
    [(near, near), (right, near), (right, bottom), (near, bottom)]
}

/// The top left corner of the box at `index`.
pub fn cell_origin(index: usize) -> (f64, f64) {
    let column = index % COLUMNS;
    let row = index / COLUMNS;
    #[allow(
        clippy::cast_precision_loss,
        reason = "a column or row is a small number, well inside f64's integers"
    )]
    let origin = (
        GRID_LEFT + column as f64 * CELL_WIDTH,
        GRID_TOP + row as f64 * CELL_HEIGHT,
    );
    origin
}

/// The template as a PDF, ready to print.
pub fn pdf() -> Vec<u8> {
    let catalog = Ref::new(1);
    let pages = Ref::new(2);
    let page = Ref::new(3);
    let content = Ref::new(4);
    let font = Ref::new(5);
    let font_name = Name(b"Helvetica");

    let mut pdf = Pdf::new();
    pdf.catalog(catalog).pages(pages);
    pdf.pages(pages).kids([page]).count(1);
    let mut page_writer = pdf.page(page);
    page_writer
        .media_box(Rect::new(0.0, 0.0, points(PAGE_WIDTH), points(PAGE_HEIGHT)))
        .parent(pages)
        .contents(content);
    page_writer.resources().fonts().pair(font_name, font);
    page_writer.finish();
    // Helvetica is one of the fonts every PDF reader has, so the template carries no font of its own.
    pdf.type1_font(font).base_font(Name(b"Helvetica"));
    pdf.stream(content, &page_content(font_name).finish());
    pdf.finish()
}

fn page_content(font: Name) -> Content {
    let mut content = Content::new();
    content.set_fill_rgb(0.0, 0.0, 0.0);
    for (x, y) in marker_centres() {
        fill_rectangle(
            &mut content,
            x - MARKER_SIZE / 2.0,
            y - MARKER_SIZE / 2.0,
            MARKER_SIZE,
            MARKER_SIZE,
        );
    }
    content.set_fill_rgb(0.35, 0.35, 0.35);
    write_text(
        &mut content,
        font,
        9.0,
        (GRID_LEFT + MARKER_SIZE + 2.0, 17.0),
        "Write one character in each box with a dark pen, on the baseline. Keep the black squares in the photo.",
    );
    let (red, green, blue) = DROP_OUT_RGB;
    content.set_stroke_rgb(red, green, blue);
    content.set_fill_rgb(red, green, blue);
    for (index, character) in CHARACTERS.chars().enumerate() {
        draw_cell(&mut content, font, index, character);
    }
    content
}

fn draw_cell(content: &mut Content, font: Name, index: usize, character: char) {
    let (left, top) = cell_origin(index);
    content.set_line_width(0.6);
    content.set_dash_pattern([], 0.0);
    stroke_rectangle(content, left, top, CELL_WIDTH, CELL_HEIGHT);
    stroke_line(content, left, top + BASELINE, CELL_WIDTH);
    content.set_line_width(0.4);
    content.set_dash_pattern([2.0, 2.0], 0.0);
    stroke_line(content, left, top + CAP_LINE, CELL_WIDTH);
    stroke_line(content, left, top + X_HEIGHT_LINE, CELL_WIDTH);
    write_text(content, font, 10.0, (left + 1.2, top + 4.2), &character.to_string());
}

fn fill_rectangle(content: &mut Content, left: f64, top: f64, width: f64, height: f64) {
    content.rect(
        points(left),
        points(PAGE_HEIGHT - top - height),
        points(width),
        points(height),
    );
    content.fill_nonzero();
}

fn stroke_rectangle(content: &mut Content, left: f64, top: f64, width: f64, height: f64) {
    content.rect(
        points(left),
        points(PAGE_HEIGHT - top - height),
        points(width),
        points(height),
    );
    content.stroke();
}

fn stroke_line(content: &mut Content, left: f64, y: f64, width: f64) {
    content.move_to(points(left), points(PAGE_HEIGHT - y));
    content.line_to(points(left + width), points(PAGE_HEIGHT - y));
    content.stroke();
}

/// Writes ASCII `text` with its baseline's start at `start`, in millimetres from the page's top left.
fn write_text(content: &mut Content, font: Name, size: f32, start: (f64, f64), text: &str) {
    content.begin_text();
    content.set_font(font, size);
    content.next_line(points(start.0), points(PAGE_HEIGHT - start.1));
    content.show(Str(text.as_bytes()));
    content.end_text();
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "a page's millimetres fit f32 with room to spare"
)]
fn points(millimetres: f64) -> f32 {
    millimetres as f32 * POINTS_PER_MILLIMETRE
}
