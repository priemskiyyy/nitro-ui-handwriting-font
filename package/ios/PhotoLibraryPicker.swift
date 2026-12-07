internal import Foundation
internal import ImageIO
internal import NitroModules
internal import PhotosUI
internal import UIKit
internal import UniformTypeIdentifiers

/// Photos' picker, for one photo. It runs in a process of its own, so the app needs no permission to read Photos.
final class PhotoLibraryPicker: NSObject, PHPickerViewControllerDelegate {
  private let onPicked: (Result<(UIImage, Double)?, any Error>) -> Void
  /// Itself, while it shows: UIKit holds a picker's delegate weakly.
  private var showing: NSObject?

  /// Calls `onPicked` on the main thread with the photo picked, upright, and how long decoding it took, or with nil if
  /// none was.
  init(onPicked: @escaping (Result<(UIImage, Double)?, any Error>) -> Void) {
    self.onPicked = onPicked
  }

  func present(from presenter: UIViewController) {
    var configuration = PHPickerConfiguration()
    configuration.filter = .images
    configuration.selectionLimit = 1
    let picker = PHPickerViewController(configuration: configuration)
    picker.delegate = self
    showing = self
    presenter.present(picker, animated: true)
  }

  func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
    picker.dismiss(animated: true)
    showing = nil
    guard let provider = results.first?.itemProvider else {
      onPicked(.success(nil))
      return
    }
    provider.loadFileRepresentation(forTypeIdentifier: UTType.image.identifier) { [onPicked] url, error in
      // The file is deleted once this returns, so it's decoded here.
      let decoded = Result {
        guard let url else {
          throw error ?? RuntimeError("Photos handed over no file for the photo.")
        }
        return try measure { try PhotoDecoding.upright(at: url) }
      }
      DispatchQueue.main.async { onPicked(decoded.map { image, milliseconds in (UIImage(cgImage: image), milliseconds) }) }
    }
  }
}
