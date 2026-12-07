internal import Foundation

/// The `handwriting` folder in the app's temporary folder, where the template and fonts are written before they're
/// shared, and fontc's source goes on the way.
func handwritingFolder() throws -> URL {
  let folder = FileManager.default.temporaryDirectory.appendingPathComponent("handwriting", isDirectory: true)
  try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
  return folder
}
