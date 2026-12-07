internal import NitroModules
internal import UIKit

/// The window the app is in: where the camera, the library and the share sheet come up.
func keyWindow() throws -> UIWindow {
  let windows = UIApplication.shared.connectedScenes
    .compactMap { $0 as? UIWindowScene }
    .flatMap(\.windows)
  guard let window = windows.first(where: \.isKeyWindow) ?? windows.first else {
    throw RuntimeError("The app has no window to show the camera, the library or the share sheet in.")
  }
  return window
}
