internal import Foundation
internal import ImageIO
internal import NitroModules

/// Decoding a photo the size the scan wants it.
enum PhotoDecoding {
  /// The longest side a photo is decoded to: a page that fills it is still some 16 pixels to a millimetre, more than
  /// the 10 the scan samples at, and a 24 or 48 megapixel photo isn't decoded whole.
  static let longestSide = 4032

  /// The photo in the file at `url`, decoded with Image I/O no bigger than `longestSide` and turned upright, as its
  /// orientation says, in the same step. HEIC, which iPhones take photos in, decodes like any other.
  static func upright(at url: URL) throws -> CGImage {
    guard let source = CGImageSourceCreateWithURL(url as CFURL, nil) else {
      throw RuntimeError("The photo can't be read.")
    }
    let options: [CFString: Any] = [
      kCGImageSourceCreateThumbnailFromImageAlways: true,
      kCGImageSourceCreateThumbnailWithTransform: true,
      kCGImageSourceThumbnailMaxPixelSize: longestSide,
    ]
    guard let image = CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary) else {
      throw RuntimeError("The photo can't be decoded.")
    }
    return image
  }
}
