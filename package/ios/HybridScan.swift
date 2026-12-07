internal import Foundation
internal import HandwritingCore
internal import NitroModules

/// A photo of the template being made into a font, on a thread of its own. NitroUI calls it on the main thread, and it
/// resolves and reports progress there.
final class HybridScan: HybridScanSpec {
  private let core: ScanCore
  private let thread: ScanThread
  /// The last font built, which the scan's thread hands to the main thread.
  private var lastFont: Data?

  init(core: ScanCore, thread: ScanThread) throws {
    self.core = core
    self.thread = thread
    try super.init()
  }

  deinit {
    thread.stop()
  }

  var memorySize: Int {
    core.byteCount
  }

  func traceAll(onBox: any Callback<(TracedBox), Void>) throws -> any Promise<Void> {
    dispatchPrecondition(condition: .onQueue(.main))
    let promise = Promise_void.pending()
    thread.run { [core] in
      for index in 0..<handwriting_character_count() {
        let (hasInk, milliseconds) = measure { core.trace(boxAt: index) }
        let box = TracedBox(index: Double(index), hasInk: hasInk, milliseconds: milliseconds)
        DispatchQueue.main.async { onBox.callAndForget(box) }
      }
      DispatchQueue.main.async { promise.resolve() }
    }
    return promise
  }

  func buildFont(family: String) throws -> any Promise<FontFile> {
    dispatchPrecondition(condition: .onQueue(.main))
    let folder = try handwritingFolder()
    let promise = Promise___HandwritingFont__FontFile.pending()
    thread.run { [core] in
      let built = Result {
        let (data, milliseconds) = try measure { try core.font(named: family, sourceIn: folder) }
        let file = folder.appendingPathComponent(Self.fileName(for: family), isDirectory: false)
        try data.write(to: file, options: .atomic)
        return (data, file, milliseconds)
      }
      let glyphCount = core.glyphCount
      DispatchQueue.main.async { [weak self] in
        promise.settle(
          with: built.map { data, file, milliseconds in
            self?.lastFont = data
            return FontFile(
              path: file.path,
              byteCount: Double(data.count),
              glyphCount: Double(glyphCount),
              milliseconds: milliseconds
            )
          })
      }
    }
    return promise
  }

  func fontData() throws -> ArrayBuffer {
    dispatchPrecondition(condition: .onQueue(.main))
    guard let lastFont else {
      throw RuntimeError("No font has been built from this scan yet.")
    }
    return try ArrayBuffer.copy(data: lastFont)
  }

  /// The font's file name: the family name, with what a file name can't hold left out.
  private static func fileName(for family: String) -> String {
    let kept = family.unicodeScalars.filter { !CharacterSet(charactersIn: "/\\:").contains($0) && $0.value >= 0x20 }
    let name = String(String.UnicodeScalarView(kept)).trimmingCharacters(in: .whitespaces)
    guard !name.isEmpty, !name.hasPrefix(".") else {
      return "Handwriting.ttf"
    }
    return "\(name).ttf"
  }
}
