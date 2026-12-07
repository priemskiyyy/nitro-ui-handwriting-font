internal import UIKit

extension UIViewController {
  /// The view controller presented last above this one, which the camera, the library and the share sheet come up
  /// from.
  var topmost: UIViewController {
    guard let presentedViewController else {
      return self
    }
    return presentedViewController.topmost
  }
}
