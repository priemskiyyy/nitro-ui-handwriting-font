internal import Foundation
internal import HandwritingCore
internal import NitroModules

/// A scan in the Rust core: a photo of the template with its page found, and the boxes traced so far. It's used only
/// on its scan's thread.
final class ScanCore {
  private let scan: OpaquePointer

  /// Finds the template in `pixels`, or throws if its four black squares aren't all in the photo.
  init(pixels: RgbaPixels) throws {
    let found = handwriting_scan_create(
      pixels.bytes.assumingMemoryBound(to: UInt8.self),
      UInt32(pixels.width),
      UInt32(pixels.height),
      pixels.rowLength
    )
    guard let found else {
      throw RuntimeError(
        "The four black squares in the template's corners aren't all in the photo. Take it again with the whole page in."
      )
    }
    scan = found
    byteCount = pixels.width * pixels.height
  }

  deinit {
    handwriting_scan_destroy(scan)
  }

  /// Roughly what the scan holds: the photo's brightness, a byte a pixel.
  let byteCount: Int

  /// How many of the boxes traced had writing in them.
  var glyphCount: Int {
    handwriting_scan_glyph_count(scan)
  }

  /// Traces the box at `index`, and says whether it had writing in it.
  func trace(boxAt index: Int) -> Bool {
    handwriting_scan_trace(scan, index)
  }

  /// The font built from the boxes traced, named `family`, with its source written into `directory`.
  func font(named family: String, sourceIn directory: URL) throws -> Data {
    let familyBytes = Array(family.utf8)
    let directoryBytes = Array(directory.path.utf8)
    let bytes = handwriting_scan_font(scan, familyBytes, familyBytes.count, directoryBytes, directoryBytes.count)
    guard let data = bytes.data else {
      var length = 0
      let message = handwriting_scan_failure(scan, &length)
      throw RuntimeError(String(decoding: UnsafeBufferPointer(start: message, count: length), as: UTF8.self))
    }
    defer { handwriting_bytes_free(bytes) }
    return Data(bytes: data, count: bytes.length)
  }
}
