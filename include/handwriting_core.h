// The C ABI of handwriting_core, the Rust crate at the root of this repository. src/abi.rs documents each function, and
// its doc comments are the contract: keep the two in step.

#ifndef HANDWRITING_CORE_H
#define HANDWRITING_CORE_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// The Swift module that imports this header builds with C++ interoperability, and the JNI bridge is C++, both of which
// would otherwise expect C++-mangled names that Rust doesn't export.
#ifdef __cplusplus
extern "C" {
#endif

/// A photo of the template, its boxes as far as they're traced, and what went wrong last, opaque to C.
typedef struct HandwritingScan HandwritingScan;

/// Bytes the caller frees with handwriting_bytes_free. `data` is null when there are none.
typedef struct HandwritingBytes {
  uint8_t *_Nullable data;
  size_t length;
} HandwritingBytes;

/// Where things are on the template, in millimetres from the top left of an A4 page. Boxes follow on row by row from
/// the first, `columns` to a row. In a box, capitals reach the cap line and lowercase letters the x-height line, and
/// every character sits on the baseline, each measured from the box's top.
typedef struct HandwritingLayout {
  double page_width;
  double page_height;
  double marker_size;
  double marker_inset;
  double grid_left;
  double grid_top;
  size_t columns;
  double cell_width;
  double cell_height;
  double cap_line;
  double x_height_line;
  double baseline;
} HandwritingLayout;

/// Where things are on the template.
HandwritingLayout handwriting_template_layout(void);

/// How many characters the template has a box for.
size_t handwriting_character_count(void);

/// The character the box at `index`, from 0, is for, as a Unicode scalar value, or 0 past the last box.
uint32_t handwriting_character(size_t index);

/// The template as a PDF, ready to print: an A4 page with a box for each character. Free it with
/// handwriting_bytes_free.
HandwritingBytes handwriting_template_pdf(void);

/// Reads a photo of the filled-in template: `width` by `height` pixels of RGBA, `row_length` bytes from the start of
/// one row to the next. Returns null when the four black squares in the template's corners aren't all in the photo.
/// Destroy the scan with handwriting_scan_destroy.
HandwritingScan *_Nullable handwriting_scan_create(const uint8_t *_Nonnull rgba, uint32_t width, uint32_t height,
                                                   size_t row_length);

/// Destroys a scan. Don't use it afterwards.
void handwriting_scan_destroy(HandwritingScan *_Nonnull scan);

/// Cuts the box at `index`, from 0, out of the photo, tells its ink from the paper and the guides, and traces the ink
/// with vtracer. Returns whether the box had ink in it. Tracing a box again replaces what it gave before. Nothing else
/// may use the scan during the call.
bool handwriting_scan_trace(HandwritingScan *_Nonnull scan, size_t index);

/// How many of the boxes traced so far had writing in them: the characters a font built now would have a glyph for.
size_t handwriting_scan_glyph_count(const HandwritingScan *_Nonnull scan);

/// Builds a font from the boxes traced so far, named with the `family_length` bytes of UTF-8 at `family`, and returns
/// it as the bytes of a TrueType file. Its source is written, as a UFO, into the folder whose path is the
/// `directory_length` bytes of UTF-8 at `directory`. When the font can't be built, the bytes are null and
/// handwriting_scan_failure says why. Nothing else may use the scan during the call.
HandwritingBytes handwriting_scan_font(HandwritingScan *_Nonnull scan, const uint8_t *_Nullable family,
                                       size_t family_length, const uint8_t *_Nullable directory,
                                       size_t directory_length);

/// Why the last handwriting_scan_font built no font, as UTF-8 without a terminating NUL, `length` bytes long. It
/// belongs to the scan, and lasts until the next call that changes the scan.
const uint8_t *_Nonnull handwriting_scan_failure(const HandwritingScan *_Nonnull scan, size_t *_Nonnull length);

/// Frees bytes from handwriting_template_pdf or handwriting_scan_font, as they were returned. Null bytes are left alone.
void handwriting_bytes_free(HandwritingBytes bytes);

#ifdef __cplusplus
}
#endif

#endif
