internal import NitroModules
internal import UIKit

extension UIImage {
  /// The image's pixels the right way up. A photo taken with the phone held sideways is stored sideways, with an
  /// orientation saying how to turn it, which only UIKit's drawing applies, so it's drawn again, on the main thread.
  func uprightPixels() throws -> CGImage {
    dispatchPrecondition(condition: .onQueue(.main))
    if imageOrientation == .up, let cgImage {
      return cgImage
    }
    let format = UIGraphicsImageRendererFormat()
    format.scale = scale
    format.opaque = true
    let drawn = UIGraphicsImageRenderer(size: size, format: format).image { _ in draw(at: .zero) }
    guard let cgImage = drawn.cgImage else {
      throw RuntimeError("The photo has no pixels to read.")
    }
    return cgImage
  }
}
