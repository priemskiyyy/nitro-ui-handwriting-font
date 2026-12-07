internal import NitroModules
internal import UIKit

/// The system camera, for one photo. iOS asks for permission to use it the first time, with the reason the app's
/// Info.plist gives under NSCameraUsageDescription.
final class CameraPicker: NSObject, UIImagePickerControllerDelegate, UINavigationControllerDelegate {
  private let onTaken: (Result<UIImage?, any Error>) -> Void
  /// Itself, while it shows: UIKit holds a picker's delegate weakly.
  private var showing: NSObject?

  /// Calls `onTaken` on the main thread with the photo taken, or with nil if the camera was closed without one.
  init(onTaken: @escaping (Result<UIImage?, any Error>) -> Void) {
    self.onTaken = onTaken
  }

  func present(from presenter: UIViewController) throws {
    guard UIImagePickerController.isSourceTypeAvailable(.camera) else {
      throw RuntimeError("This phone has no camera. Pick a photo from the library instead.")
    }
    let camera = UIImagePickerController()
    camera.sourceType = .camera
    camera.cameraCaptureMode = .photo
    camera.delegate = self
    showing = self
    presenter.present(camera, animated: true)
  }

  func imagePickerController(
    _ picker: UIImagePickerController,
    didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]
  ) {
    picker.dismiss(animated: true)
    showing = nil
    onTaken(.success(info[.originalImage] as? UIImage))
  }

  func imagePickerControllerDidCancel(_ picker: UIImagePickerController) {
    picker.dismiss(animated: true)
    showing = nil
    onTaken(.success(nil))
  }
}
