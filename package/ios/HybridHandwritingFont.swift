internal import Foundation
internal import HandwritingCore
internal import NitroModules
internal import NitroUIRenderer
internal import UIKit

/// The template, the camera and the library, and the scans that make fonts. NitroUI calls it on the main thread, where
/// UIKit lives, and it resolves there.
final class HybridHandwritingFont: HybridHandwritingFontSpec {
  static func characters() throws -> String {
    let scalars = (0..<handwriting_character_count()).compactMap { Unicode.Scalar(handwriting_character($0)) }
    return String(String.UnicodeScalarView(scalars))
  }

  static func writeTemplate() throws -> any Promise<String> {
    dispatchPrecondition(condition: .onQueue(.main))
    let bytes = handwriting_template_pdf()
    defer { handwriting_bytes_free(bytes) }
    guard let data = bytes.data else {
      throw RuntimeError("The template couldn't be written.")
    }
    let file = try handwritingFolder().appendingPathComponent("Handwriting template.pdf", isDirectory: false)
    try Data(bytes: data, count: bytes.length).write(to: file, options: .atomic)
    return Promise_swift__String.resolved(with: file.path)
  }

  static func choosePhoto(source: PhotoSource) throws -> any Promise<ChosenPhoto> {
    dispatchPrecondition(condition: .onQueue(.main))
    guard let root = try keyWindow().rootViewController else {
      throw RuntimeError("The app's window shows nothing to show the camera or the library from.")
    }
    let promise = Promise___HandwritingFont__ChosenPhoto.pending()
    let onChosen = { (chosen: Result<(UIImage, Double)?, any Error>) in
      promise.settle(
        with: chosen.flatMap { picked in
          Result {
            ChosenPhoto(photo: try picked.map { try HybridImage(uiImage: $0.0) }, decodeMilliseconds: picked?.1 ?? 0)
          }
        })
    }
    if source == .camera {
      try CameraPicker(onTaken: { taken in onChosen(taken.map { image in image.map { ($0, 0) } }) })
        .present(from: root.topmost)
      return promise
    }
    if source == .library {
      PhotoLibraryPicker(onPicked: onChosen).present(from: root.topmost)
      return promise
    }
    throw RuntimeError("There's no photo source \(source).")
  }

  static func scan(photo: any HybridImageSpec) throws -> any Promise<any HybridScanSpec> {
    dispatchPrecondition(condition: .onQueue(.main))
    guard let image = (photo as? any NativeImage)?.uiImage else {
      throw RuntimeError("The photo isn't an image NitroUI made.")
    }
    let pixels = try image.uprightPixels()
    let thread = ScanThread(name: "Handwriting scan")
    let promise = Promise___HandwritingFont__HybridScanSpec_cxx.pending()
    thread.run {
      let found = Result { try ScanCore(pixels: try RgbaPixels(drawing: pixels)) }
      DispatchQueue.main.async {
        promise.settle(with: found.flatMap { core in Result { try HybridScan(core: core, thread: thread) as any HybridScanSpec } })
        if case .failure = found {
          thread.stop()
        }
      }
    }
    return promise
  }

  static func share(path: String) throws -> any Promise<Void> {
    dispatchPrecondition(condition: .onQueue(.main))
    guard FileManager.default.fileExists(atPath: path) else {
      throw RuntimeError("There's no file at \(path) to share.")
    }
    guard let root = try keyWindow().rootViewController else {
      throw RuntimeError("The app's window shows nothing to share from.")
    }
    let presenter = root.topmost
    let sheet = UIActivityViewController(activityItems: [URL(fileURLWithPath: path)], applicationActivities: nil)
    // An iPad shows the sheet as a popover, which needs somewhere to point.
    sheet.popoverPresentationController?.sourceView = presenter.view
    sheet.popoverPresentationController?.sourceRect = CGRect(
      x: presenter.view.bounds.midX,
      y: presenter.view.bounds.maxY,
      width: 0,
      height: 0
    )
    let promise = Promise_void.pending()
    presenter.present(sheet, animated: true) { promise.resolve() }
    return promise
  }
}
