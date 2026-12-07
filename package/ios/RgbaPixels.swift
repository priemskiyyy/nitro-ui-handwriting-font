internal import CoreGraphics
internal import NitroModules

/// A photo's pixels as the Rust core reads them: RGBA, row after row from the top.
final class RgbaPixels {
  let width: Int
  let height: Int
  let rowLength: Int
  let bytes: UnsafeMutableRawPointer

  /// Draws `image` into RGBA memory of its own, with Core Graphics alone, so it can run off the main thread.
  init(drawing image: CGImage) throws {
    let width = image.width
    let height = image.height
    guard width > 0, height > 0 else {
      throw RuntimeError("The photo has no pixels.")
    }
    let rowLength = width * 4
    let bytes = UnsafeMutableRawPointer.allocate(byteCount: rowLength * height, alignment: 16)
    guard
      let context = CGContext(
        data: bytes,
        width: width,
        height: height,
        bitsPerComponent: 8,
        bytesPerRow: rowLength,
        space: CGColorSpace(name: CGColorSpace.sRGB) ?? CGColorSpaceCreateDeviceRGB(),
        bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue
      )
    else {
      bytes.deallocate()
      throw RuntimeError("The photo couldn't be drawn into memory.")
    }
    context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
    self.width = width
    self.height = height
    self.rowLength = rowLength
    self.bytes = bytes
  }

  deinit {
    bytes.deallocate()
  }
}
